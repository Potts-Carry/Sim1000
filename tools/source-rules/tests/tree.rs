// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Whole trees through the public entry point.

#[cfg(test)]
mod trees {
    use std::path::{Path, PathBuf};

    use source_rules::args::Args;
    use source_rules::job::run_blocking;
    use source_rules::{Error, Finding};

    const HEAD: &str = "// SPDX-License-Identifier: AGPL-3.0-or-later\n";

    struct Tree(PathBuf);

    impl Tree {
        /// A tree that breaks no rule.
        /// Every package shares cargo's folder for tests, so the path has the package in it.
        fn new(name: &str) -> Self {
            let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
                .join(env!("CARGO_PKG_NAME"))
                .join(name);
            if root.exists() {
                std::fs::remove_dir_all(&root).unwrap();
            }
            let tree = Self(root);
            tree.write("words.txt", "acme\n");
            tree.write("logic/src/lib.rs", &format!("{HEAD}//! About.\nmod a;\n"));
            tree.write("logic/src/a.rs", &format!("{HEAD}fn a() {{}}\n"));
            tree.write("tool/src/main.rs", &format!("{HEAD}fn main() {{}}\n"));
            tree
        }

        fn write(&self, file: &str, text: &str) {
            let path = self.0.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }

        fn args(&self) -> Args {
            Args {
                root: self.0.clone(),
                words: "words.txt".into(),
                exempt: vec!["quoted".into()],
                logic: vec!["logic".into()],
            }
        }

        fn findings(&self) -> Vec<Finding> {
            run_blocking(&self.args()).unwrap().findings
        }

        /// The only finding, after `file` was given `text`.
        fn breaks(&self, file: &str, text: &str) {
            self.write(file, text);
            let findings = self.findings();
            assert!(
                matches!(findings.as_slice(), [one] if one.file == Path::new(file)),
                "{file}: {findings:?}"
            );
        }
    }

    #[test]
    fn a_tree_that_keeps_every_rule_passes() {
        let tree = Tree::new("good");
        tree.write("quoted/table.md", "Acme said so\n");
        tree.write("target/CACHEDIR.TAG", "");
        tree.write("target/mod.rs", "acme");
        tree.write(".git/config", "acme");
        let report = run_blocking(&tree.args()).unwrap();
        assert_eq!((report.findings.as_slice(), report.files), (&[][..], 5));
    }

    #[test]
    fn each_rule_reaches_the_files_it_is_for() {
        let logic = |body: &str| format!("{HEAD}fn a() {{\n    {body}\n}}\n");
        for (name, file, text) in [
            ("licence", "tool/src/b.rs", "fn b() {}\n".to_string()),
            ("word", "README.md", "By Acme\n".into()),
            ("name", "tool/src/mod.rs", HEAD.into()),
            ("counter", "tool/src/b.rs", logic("n += 1;")),
            ("loop", "logic/src/b.rs", logic("loop {}")),
        ] {
            Tree::new(name).breaks(file, &text);
        }
    }

    #[test]
    fn a_tool_may_loop_and_a_test_may_count() {
        let tree = Tree::new("free");
        tree.write("tool/src/b.rs", &format!("{HEAD}fn b() {{ loop {{}} }}\n"));
        for file in ["logic/src/a/tests.rs", "logic/tests/a.rs"] {
            tree.write(file, &format!("{HEAD}fn b() {{ loop {{ n += 1; }} }}\n"));
        }
        assert_eq!(tree.findings(), []);
    }

    #[test]
    fn a_check_that_would_look_at_nothing_is_an_error() {
        let tree = Tree::new("nothing");
        let mut args = tree.args();
        args.logic = vec!["logic".into(), "moved".into()];
        let error = run_blocking(&args).unwrap_err();
        assert!(matches!(error, Error::NothingThere { .. }), "{error}");
        tree.write("words.txt", "# none yet\n");
        let error = run_blocking(&tree.args()).unwrap_err();
        assert!(matches!(error, Error::NoWords { .. }), "{error}");
    }

    #[test]
    fn the_program_exits_by_outcome() {
        let tree = Tree::new("program");
        let run = |more: &[&str]| {
            std::process::Command::new(env!("CARGO_BIN_EXE_source-rules"))
                .arg("--root")
                .arg(&tree.0)
                .args(more)
                .output()
                .unwrap()
        };
        assert_eq!(run(&["--words", "words.txt"]).status.code(), Some(0));
        assert_eq!(run(&[]).status.code(), Some(2));
        tree.write("README.md", "Acme\n");
        let out = run(&["--words", "words.txt"]);
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(
            String::from_utf8(out.stderr).unwrap(),
            "README.md:1: `acme` is another maker's name\n5 files, 1 wrong\n"
        );
    }
}
