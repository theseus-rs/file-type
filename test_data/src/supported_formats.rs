use file_type::sources;
use std::path::Path;
use std::{fs, io};

pub(crate) fn generate(file_name: &Path) -> io::Result<()> {
    let mut file_types = sources::file_types().collect::<Vec<_>>();
    file_types.sort();

    let file_type_table = file_types
        .iter()
        .map(|file_type| {
            let source = format!("{:?}", file_type.source_type());
            let id = file_type.id();
            let name = file_type.name();
            let media_types = file_type.media_types().join(", ");
            let extensions = file_type.extensions().join(", ");
            format!("| {source} | {id} | {name} | {extensions} | {media_types} |")
        })
        .collect::<Vec<String>>();

    let file_type_table = file_type_table.join("\n");
    let file_type_table = [
        format!("# File Types ({})\n", file_types.len()),
        "| Source | Id | Name | Extensions | Media Types |".to_string(),
        "| ---- | ---- | ---- | ----------- | ---------- |".to_string(),
        file_type_table,
    ]
    .join("\n");

    fs::write(file_name, file_type_table)
}
