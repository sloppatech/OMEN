use crate::agent::tools::{ScpBuildTool, ScpLoadTool, Tool};
use crate::config::{Config, SecurityConfig};

fn permissive_security() -> SecurityConfig {
    let mut sec = Config::default().security;
    sec.restrict_to_cwd = false;
    sec
}

#[tokio::test]
async fn scp_build_is_deterministic_over_file_order_and_paths() {
    let tmp = std::env::temp_dir().join(format!(
        "omen_scp_test_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ));
    std::fs::create_dir_all(&tmp).unwrap();

    let a = tmp.join("a.rs");
    let b = tmp.join("b.rs");
    std::fs::write(&a, "fn a() { let x = 1; }\n").unwrap();
    std::fs::write(&b, "fn b() { let y = 2; }\n").unwrap();

    let out_dir = tmp.join("SCP_OUT");
    std::fs::create_dir_all(&out_dir).unwrap();

    let tool = ScpBuildTool;
    let security = permissive_security();
    let config = Config::default();

    // Same files, different ordering and absolute-vs-relative inputs should produce same hash,
    // because the tool sorts inputs and normalizes stored paths to cwd-relative when possible.
    let args1 = serde_json::json!({
        "files": [a.to_string_lossy(), b.to_string_lossy()],
        "representation": "hybrid",
        "output_dir": out_dir.to_string_lossy(),
        "supplements": [
            { "kind": "repo_map_lite", "title": "Repo map", "provider": "repo_map", "text": "a.rs\nb.rs\n" },
            { "kind": "memory_semantic", "title": "Memory (semantic)", "provider": "vectordb", "text": "- [factual] 123: foo\n" }
        ]
    });
    let args2 = serde_json::json!({
        "files": [b.to_string_lossy(), a.to_string_lossy()],
        "representation": "hybrid",
        "output_dir": out_dir.to_string_lossy(),
        "supplements": [
            { "kind": "memory_semantic", "title": "Memory (semantic)", "provider": "vectordb", "text": "- [factual] 123: foo\n" },
            { "kind": "repo_map_lite", "title": "Repo map", "provider": "repo_map", "text": "a.rs\nb.rs\n" }
        ]
    });

    let r1 = tool.execute(args1, &security, &config).await.unwrap();
    let r2 = tool.execute(args2, &security, &config).await.unwrap();

    let h1 = r1
        .lines()
        .find(|l| l.starts_with("SCP built: "))
        .unwrap()
        .replace("SCP built: ", "");
    let h2 = r2
        .lines()
        .find(|l| l.starts_with("SCP built: "))
        .unwrap()
        .replace("SCP built: ", "");
    assert_eq!(h1, h2);

    // Ensure the SCP can be loaded back and rendered as a prompt.
    let load_tool = ScpLoadTool;
    let load_args = serde_json::json!({
        "hash": h1,
        "output_dir": out_dir.to_string_lossy(),
        "mode": "prompt"
    });
    let loaded = load_tool
        .execute(load_args, &security, &config)
        .await
        .unwrap();
    assert!(loaded.contains("<scp>"));
    assert!(loaded.contains("```ast-nit"));

    // Ensure scp_list can see the file.
    let list_tool = crate::agent::tools::ScpListTool;
    let list_args = serde_json::json!({
        "output_dir": out_dir.to_string_lossy(),
        "max": 10
    });
    let listed = list_tool
        .execute(list_args, &security, &config)
        .await
        .unwrap();
    assert!(listed.contains("SCP list:"));
}
