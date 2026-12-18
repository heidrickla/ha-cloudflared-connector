//! Compare the image defaults with the published release. Only the explicit live check needs a network.
use serde_json::Value;
use std::process::Command;

const DOCKERFILE: &str = include_str!("../../Dockerfile");
const LATEST: &str = "https://api.github.com/repos/cloudflare/cloudflared/releases/latest";

fn pin<'a>(dockerfile: &'a str, name: &str) -> Result<&'a str, String> {
    let mut values = dockerfile.lines().filter_map(|line| {
        let (key, value) = line.split_once('=')?;
        let mut words = key.split_whitespace();
        (words.next()?.eq_ignore_ascii_case("ARG") && words.next()? == name).then(|| value.trim())
    });
    match (values.next(), values.next()) {
        (Some(value), None) if !value.is_empty() => Ok(value),
        _ => Err(format!("expected one Dockerfile default for {name}")),
    }
}

fn verify<'a>(dockerfile: &str, release: &'a Value) -> Result<&'a str, String> {
    if release["draft"] != false || release["prerelease"] != false {
        return Err("expected a published stable cloudflared release".into());
    }
    let tag = release["tag_name"].as_str().ok_or("missing release tag")?;
    let version = pin(dockerfile, "CLOUDFLARED_VERSION")?;
    if tag != version {
        return Err(format!(
            "Dockerfile pins cloudflared {version}, latest stable is {tag}. Update CLOUDFLARED_VERSION and both SHA-256 pins together."
        ));
    }
    let assets = release["assets"]
        .as_array()
        .ok_or("missing release assets")?;
    for (arg, binary) in [
        ("CLOUDFLARED_SHA256_AMD64", "cloudflared-linux-amd64"),
        ("CLOUDFLARED_SHA256_AARCH64", "cloudflared-linux-arm64"),
    ] {
        let mut matches = assets.iter().filter(|a| a["name"] == binary);
        let (Some(asset), None) = (matches.next(), matches.next()) else {
            return Err(format!("expected one {binary} in release {tag}"));
        };
        let sha = asset["digest"]
            .as_str()
            .and_then(|d| d.strip_prefix("sha256:"))
            .filter(|d| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or_else(|| format!("missing or invalid SHA-256 for {binary} in release {tag}"))?;
        if pin(dockerfile, arg)? != sha {
            return Err(format!(
                "{arg} differs from {binary} in release {tag}. Verify the download against {sha}."
            ));
        }
    }
    Ok(tag)
}

#[test]
#[ignore = "contacts GitHub during repository checks only"]
fn latest_cloudflared() {
    let output = Command::new("curl")
        .args(["-q", "-fsS", "--proto", "=https"])
        .args(["--connect-timeout", "5", "--max-time", "20"])
        .args(["--retry", "2", "--retry-max-time", "45", LATEST])
        .output()
        .expect("install curl to check the latest cloudflared release");
    assert!(
        output.status.success(),
        "Could not verify {LATEST}. Retry the check. {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let release = serde_json::from_slice(&output.stdout).expect("expected GitHub release JSON");
    let tag = verify(DOCKERFILE, &release).unwrap_or_else(|error| panic!("{error}"));
    println!("Verified cloudflared {tag} and both Linux SHA-256 pins");
}

fn fixture() -> (String, Value) {
    let amd = "a".repeat(64);
    let arm = "b".repeat(64);
    let dockerfile = format!(
        "ARG CLOUDFLARED_VERSION=2026.12.2\nARG CLOUDFLARED_SHA256_AMD64={amd}\nARG CLOUDFLARED_SHA256_AARCH64={arm}\n"
    );
    let release = serde_json::json!({
        "tag_name": "2026.12.2", "draft": false, "prerelease": false,
        "assets": [
            {"name": "cloudflared-linux-arm64.deb", "digest": null},
            {"name": "cloudflared-linux-arm64", "digest": format!("sha256:{arm}")},
            {"name": "cloudflared-linux-amd64", "digest": format!("sha256:{amd}")}
        ]
    });
    (dockerfile, release)
}

#[test]
fn only_the_exact_stable_version_passes() {
    let (file, release) = fixture();
    assert_eq!(verify(&file, &release), Ok("2026.12.2"));
    let old = file.replace("2026.12.2", "2026.12.0");
    assert!(
        verify(&old, &release)
            .unwrap_err()
            .contains("latest stable is 2026.12.2")
    );
    for field in ["draft", "prerelease"] {
        let mut invalid = release.clone();
        invalid[field] = true.into();
        assert!(verify(&file, &invalid).is_err());
        invalid[field] = Value::Null;
        assert!(verify(&file, &invalid).is_err());
    }
}

#[test]
fn both_architectures_require_their_own_checksum() {
    let (file, release) = fixture();
    for index in [1, 2] {
        let mut bad = release.clone();
        for digest in [
            Value::Null,
            "sha256:abc".into(),
            format!("sha256:{}", "c".repeat(64)).into(),
        ] {
            bad["assets"][index]["digest"] = digest;
            assert!(verify(&file, &bad).is_err());
        }
    }
}

#[test]
fn missing_or_ambiguous_inputs_fail() {
    let (file, mut release) = fixture();
    let duplicate = format!("{file}ARG CLOUDFLARED_VERSION=2026.12.0\n");
    assert!(verify(&duplicate, &release).is_err());
    assert!(verify(&file.replace("SHA256_AMD64", "OTHER"), &release).is_err());
    let duplicate = release["assets"][1].clone();
    release["assets"].as_array_mut().unwrap().push(duplicate);
    assert!(verify(&file, &release).is_err());
    release["assets"] = serde_json::json!([]);
    assert!(verify(&file, &release).is_err());
}
