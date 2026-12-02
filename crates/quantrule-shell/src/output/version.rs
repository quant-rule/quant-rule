//! Version report rendering.

use std::io::{self, Write};

use quantrule_api::VersionInfo;

/// Render what the gateway is and which contracts it speaks.
pub(crate) fn version(writer: &mut dyn Write, version: &VersionInfo) -> io::Result<()> {
    writeln!(writer, "product: {}", version.product)?;
    writeln!(writer, "api: {}", version.api)?;
    writeln!(
        writer,
        "image_digest: {}",
        version
            .image_digest
            .as_ref()
            .map_or_else(|| String::from("none"), ToString::to_string)
    )?;
    writeln!(
        writer,
        "client_contract: {}",
        if version.client_contract.is_empty() {
            "none"
        } else {
            &version.client_contract
        }
    )?;
    for (name, value) in &version.contracts {
        writeln!(writer, "contract {name}: {value}")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::version;
    use quantrule_api::VersionInfo;

    fn render(info: &VersionInfo) -> String {
        let mut buffer = Vec::new();
        version(&mut buffer, info).expect("version renders");
        String::from_utf8(buffer).expect("version is UTF-8")
    }

    #[test]
    fn an_unreported_client_contract_prints_none() {
        let mut info = VersionInfo::current("1.8.0", None);
        info.client_contract.clear();
        let text = render(&info);
        assert!(text.contains("client_contract: none"), "{text}");
    }

    #[test]
    fn the_generated_client_contract_is_printed() {
        let text = render(&VersionInfo::current("1.8.0", None));
        let expected = format!(
            "client_contract: {}",
            quantrule_api::client_contract_hash::CLIENT_CONTRACT_HASH
        );
        assert!(text.contains(&expected), "{text}");
    }

    #[test]
    fn a_reported_client_contract_prints_its_hash() {
        let info = VersionInfo::current("1.8.0", None).with_client_contract("sha256:abc");
        let text = render(&info);
        assert!(text.contains("client_contract: sha256:abc"), "{text}");
    }
}
