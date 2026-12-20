#![cfg(unix)]

use epub::doc::EpubDoc;
use mdbook_core::book::BookItem;
use mdbook_driver::MDBook;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

#[test]
fn standalone_preprocessing_is_opt_in_and_renders_only_epub() {
    let book = TempDir::new().unwrap();
    let root = book.path();
    fs::create_dir(root.join("src")).unwrap();
    fs::write(
        root.join("book.toml"),
        r#"[book]
title = "Formula"

[output.html]

[output.epub]
epub-version = 3

[preprocessor.formula]
command = "sh formula.sh"
"#,
    )
    .unwrap();
    fs::write(
        root.join("formula.sh"),
        r#"if [ "$1" = supports ]; then
    test "$2" = epub
else
    cat >/dev/null
    cat prepared.json
fi
"#,
    )
    .unwrap();
    fs::write(
        root.join("src/SUMMARY.md"),
        "# Summary\n\n- [Formula](chapter.md)\n",
    )
    .unwrap();
    fs::write(root.join("src/chapter.md"), "# Formula\n\nInline: $x^2$.\n").unwrap();
    let mut prepared = MDBook::load(root).unwrap().book;
    prepared.for_each_mut(|item| {
        if let BookItem::Chapter(chapter) = item {
            chapter.content = chapter.content.replace("$x^2$", "<var>x</var><sup>2</sup>");
        }
    });
    fs::write(
        root.join("prepared.json"),
        serde_json::to_vec(&prepared).unwrap(),
    )
    .unwrap();

    let run = |flags: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_mdbook-epub"))
            .arg("--standalone")
            .args(flags)
            .arg(root)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let mut epub = EpubDoc::new(root.join("book/epub/Formula.epub")).unwrap();
        epub.get_resource_str_by_path(Path::new("OEBPS/chapter.html"))
            .unwrap()
    };

    assert!(run(&[]).contains("$x^2$"));
    assert!(run(&["--preprocess"]).contains("<var>x</var><sup>2</sup>"));
    assert!(!root.join("book/html").exists());
}
