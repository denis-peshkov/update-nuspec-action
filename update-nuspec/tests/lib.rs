mod support;

use std::collections::HashMap;
use std::fs;

use roxmltree::Document;
use update_nuspec::{
    build_ordered_result_list, compare_dependencies, get_package_references_for_target_framework,
    process_nuspec, Dependency, DependencyComparisonResult, LibError, ProcessStatus,
};

#[test]
fn compare_dependencies_detects_added_updated_and_deleted() {
    let dependencies = vec![
        Dependency::new("A", "1.0.0"),
        Dependency::new("B", "2.0.0"),
        Dependency::new("Removed", "1.0.0"),
    ];
    let package_references = vec![
        Dependency::new("A", "1.0.0"),
        Dependency::new("B", "2.1.0"),
        Dependency::new("Added", "3.0.0"),
    ];

    let result = compare_dependencies(&dependencies, &package_references);

    assert_eq!(result.no_changes_references, vec![Dependency::new("A", "1.0.0")]);
    assert_eq!(result.updated_references, vec![Dependency::new("B", "2.1.0")]);
    assert_eq!(result.added_references, vec![Dependency::new("Added", "3.0.0")]);
    assert_eq!(result.deleted_references, vec![Dependency::new("Removed", "1.0.0")]);
}

#[test]
fn build_ordered_result_list_sorts_special_groups_first() {
    let comparison = DependencyComparisonResult {
        updated_references: vec![Dependency::new("Zebra", "1.0.0")],
        added_references: vec![
            Dependency::new("Cross.A", "1.0.0"),
            Dependency::new("Boilerplate.X", "1.0.0"),
            Dependency::new("My.Api.Contract", "1.0.0"),
        ],
        no_changes_references: vec![Dependency::new("Alpha", "1.0.0")],
        deleted_references: Vec::new(),
        outdated_references: HashMap::new(),
    };

    let ordered = build_ordered_result_list(&comparison);
    let names: Vec<_> = ordered
        .iter()
        .map(|dependency| dependency.name.as_str())
        .collect();

    assert_eq!(
        names,
        vec![
            "Cross.A",
            "Boilerplate.X",
            "My.Api.Contract",
            "Alpha",
            "Zebra"
        ]
    );
}

#[test]
fn my_package_syncs_newtonsoft_json_from_csproj() {
    let workspace = support::copy_test_data();
    let nuspec_path = workspace.path().join("MyPackage.nuspec");

    let result = process_nuspec(&nuspec_path, workspace.path(), false).expect("process");
    assert_eq!(result.status, ProcessStatus::Completed);

    let versions = support::dependency_versions(&nuspec_path, "Newtonsoft.Json");
    assert!(versions.iter().all(|version| version == "13.0.3"));
}

#[test]
fn cross_messaging_syncs_packages_per_target_framework_from_csproj() {
    let workspace = support::copy_test_data();
    let nuspec_path = workspace.path().join("Cross.Messaging.nuspec");

    let result = process_nuspec(&nuspec_path, workspace.path(), false).expect("process");
    assert_eq!(result.status, ProcessStatus::Completed);

    let mailkit_versions = support::dependency_versions(&nuspec_path, "MailKit");
    assert!(mailkit_versions.iter().all(|version| version == "4.16.0"));

    assert_eq!(
        support::dependency_version_in_group(&nuspec_path, "net8.0", "Microsoft.Extensions.Configuration"),
        Some("8.0.0".to_string())
    );
    assert_eq!(
        support::dependency_version_in_group(&nuspec_path, "net9.0", "Microsoft.Extensions.Configuration"),
        Some("9.0.15".to_string())
    );
    assert_eq!(
        support::dependency_version_in_group(&nuspec_path, "net10.0", "Microsoft.Extensions.Configuration"),
        Some("10.0.7".to_string())
    );

    assert!(!support::contains_dependency(
        &nuspec_path,
        "Microsoft.Extensions.Options.TTTT"
    ));
    assert!(!support::contains_dependency(
        &nuspec_path,
        "Microsoft.Extensions.Options.RRRRRR"
    ));

    assert_eq!(
        support::dependency_version_in_group(&nuspec_path, "net7.0", "MailKit"),
        Some("4.16.0".to_string())
    );
    assert_eq!(
        support::dependency_version_in_group(
            &nuspec_path,
            "net6.0",
            "Microsoft.Extensions.Configuration.Binder"
        ),
        Some("8.0.2".to_string())
    );
    assert_eq!(
        support::dependency_version_in_group(
            &nuspec_path,
            "net9.0",
            "Microsoft.Extensions.Configuration.Binder"
        ),
        None
    );
}

#[test]
fn boilerplate_data_filter_syncs_packages_from_csproj() {
    let workspace = support::copy_test_data();
    let nuspec_path = workspace.path().join("config.nuspec");

    let result = process_nuspec(&nuspec_path, workspace.path(), false).expect("process");
    assert_eq!(result.status, ProcessStatus::Completed);

    assert_eq!(
        support::dependency_versions(&nuspec_path, "Cross.CQRS.EF"),
        vec!["7.0.0".to_string()]
    );
    assert_eq!(
        support::dependency_versions(&nuspec_path, "Microsoft.EntityFrameworkCore"),
        vec!["6.123.47687".to_string()]
    );
    assert_eq!(
        support::dependency_versions(&nuspec_path, "Boilerplate.WebApi.Contract"),
        vec!["13.5.77".to_string()]
    );
    assert!(support::contains_dependency(
        &nuspec_path,
        "Microsoft.AspNetCore.Authentication.JwtBearer"
    ));
    assert!(!support::contains_dependency(
        &nuspec_path,
        "AspNetCore.HealthChecks.Rabbitmq"
    ));
}

#[test]
fn csproj_resolver_matches_cross_messaging_fixture() {
    let project_path = support::test_data_dir().join("Cross.Messaging.csproj");
    let project_xml = fs::read_to_string(project_path).expect("read csproj");

    let net8 = get_package_references_for_target_framework(&project_xml, "net8.0")
        .expect("net8 packages");
    assert!(net8.iter().any(|dependency| {
        dependency.name == "MailKit" && dependency.version == "4.16.0"
    }));
    assert!(net8.iter().any(|dependency| {
        dependency.name == "Microsoft.Extensions.Configuration" && dependency.version == "8.0.0"
    }));
    assert!(net8.iter().any(|dependency| {
        dependency.name == "Microsoft.Extensions.Configuration.Binder" && dependency.version == "8.0.2"
    }));
    assert!(!net8
        .iter()
        .any(|dependency| dependency.name == "Microsoft.SourceLink.GitHub"));

    let net9 = get_package_references_for_target_framework(&project_xml, "net9.0")
        .expect("net9 packages");
    assert!(!net9
        .iter()
        .any(|dependency| dependency.name == "Microsoft.Extensions.Configuration.Binder"));
    assert!(net9.iter().any(|dependency| {
        dependency.name == "Microsoft.Extensions.Configuration" && dependency.version == "9.0.15"
    }));

    let net10 = get_package_references_for_target_framework(&project_xml, "net10.0")
        .expect("net10 packages");
    assert!(net10.iter().any(|dependency| {
        dependency.name == "Microsoft.Extensions.Configuration" && dependency.version == "10.0.7"
    }));
}

#[test]
fn process_missing_metadata_id_returns_project_name_not_found() {
    let temp = tempfile::tempdir().expect("tempdir");
    let nuspec_path = temp.path().join("Broken.nuspec");
    fs::write(
        &nuspec_path,
        r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
  <metadata>
    <version>1.0.0</version>
    <dependencies />
  </metadata>
</package>"#,
    )
    .expect("write nuspec");

    let result = process_nuspec(&nuspec_path, temp.path(), true).expect("process");
    assert_eq!(result.status, ProcessStatus::ProjectNameNotFound);
}

#[test]
fn process_missing_csproj_returns_project_file_not_found() {
    let temp = tempfile::tempdir().expect("tempdir");
    let nuspec_path = temp.path().join("Orphan.nuspec");
    fs::write(
        &nuspec_path,
        r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
  <metadata>
    <id>Orphan</id>
    <version>1.0.0</version>
    <dependencies />
  </metadata>
</package>"#,
    )
    .expect("write nuspec");

    let result = process_nuspec(&nuspec_path, temp.path(), true).expect("process");
    assert_eq!(result.status, ProcessStatus::ProjectFileNotFound);
}

#[test]
fn process_invalid_xml_returns_error() {
    let temp = tempfile::tempdir().expect("tempdir");
    let nuspec_path = temp.path().join("Bad.nuspec");
    fs::write(&nuspec_path, "<not-valid-xml").expect("write nuspec");

    let error = process_nuspec(&nuspec_path, temp.path(), true).expect_err("invalid xml");
    assert!(matches!(error, LibError::InvalidXml { .. }));
}

#[test]
fn dry_run_does_not_modify_nuspec() {
    let workspace = support::copy_test_data();
    let nuspec_path = workspace.path().join("MyPackage.nuspec");
    let before = fs::read_to_string(&nuspec_path).expect("read before");

    let result = process_nuspec(&nuspec_path, workspace.path(), true).expect("process");
    assert_eq!(result.status, ProcessStatus::Completed);

    let after = fs::read_to_string(&nuspec_path).expect("read after");
    assert_eq!(before, after);
}

#[test]
fn process_missing_dependencies_returns_error() {
    let temp = tempfile::tempdir().expect("tempdir");
    let nuspec_path = temp.path().join("NoDependencies.nuspec");
    fs::write(
        &nuspec_path,
        r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
  <metadata>
    <id>MyPackage</id>
    <version>1.0.0</version>
  </metadata>
</package>"#,
    )
    .expect("write nuspec");
    fs::write(
        temp.path().join("MyPackage.csproj"),
        r#"<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><TargetFramework>net8.0</TargetFramework></PropertyGroup></Project>"#,
    )
    .expect("write csproj");

    let error = process_nuspec(&nuspec_path, temp.path(), true).expect_err("missing dependencies");
    assert!(matches!(error, LibError::MissingDependencies { .. }));
}

#[test]
fn flat_nuspec_syncs_dependencies_from_csproj() {
    let workspace = support::copy_test_data();
    let nuspec_path = workspace.path().join("config.nuspec");
    let before = support::dependency_versions(&nuspec_path, "Microsoft.AspNetCore.Authentication.JwtBearer");

    let result = process_nuspec(&nuspec_path, workspace.path(), false).expect("process");
    assert_eq!(result.status, ProcessStatus::Completed);
    assert!(result.comparison.is_some());
    assert!(result.group_comparisons.is_empty());

    let after = support::dependency_versions(&nuspec_path, "Microsoft.AspNetCore.Authentication.JwtBearer");
    assert_eq!(before, after);
    assert!(!after.is_empty());
}

#[test]
fn process_updates_outdated_flat_dependency() {
    let temp = tempfile::tempdir().expect("tempdir");
    let nuspec_path = temp.path().join("Sample.nuspec");
    fs::write(
        &nuspec_path,
        r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
  <metadata>
    <id>Sample</id>
    <version>1.0.0</version>
    <dependencies>
      <dependency id="Sample.Package" version="1.0.0" />
      <dependency id="Removed.Package" version="9.9.9" />
    </dependencies>
  </metadata>
</package>"#,
    )
    .expect("write nuspec");
    fs::write(
        temp.path().join("Sample.csproj"),
        r#"<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup><TargetFramework>net8.0</TargetFramework></PropertyGroup>
  <ItemGroup>
    <PackageReference Include="Sample.Package" Version="2.0.0" />
    <PackageReference Include="Added.Package" Version="3.0.0" />
  </ItemGroup>
</Project>"#,
    )
    .expect("write csproj");

    let result = process_nuspec(&nuspec_path, temp.path(), false).expect("process");
    assert_eq!(result.status, ProcessStatus::Completed);

    let comparison = result.comparison.expect("flat comparison");
    assert_eq!(comparison.updated_references, vec![Dependency::new("Sample.Package", "2.0.0")]);
    assert_eq!(comparison.added_references, vec![Dependency::new("Added.Package", "3.0.0")]);
    assert_eq!(comparison.deleted_references, vec![Dependency::new("Removed.Package", "9.9.9")]);

    assert_eq!(
        support::dependency_versions(&nuspec_path, "Sample.Package"),
        vec!["2.0.0".to_string()]
    );
    assert!(support::contains_dependency(&nuspec_path, "Added.Package"));
    assert!(!support::contains_dependency(&nuspec_path, "Removed.Package"));
}

#[test]
fn process_empty_dependencies_single_tfm_writes_flat() {
    let temp = tempfile::tempdir().expect("tempdir");
    let nuspec_path = temp.path().join("Sample.nuspec");
    fs::write(
        &nuspec_path,
        r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
  <metadata>
    <id>Sample</id>
    <version>1.0.0</version>
    <dependencies>
    </dependencies>
  </metadata>
</package>"#,
    )
    .expect("write nuspec");
    fs::write(
        temp.path().join("Sample.csproj"),
        r#"<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup><TargetFramework>net8.0</TargetFramework></PropertyGroup>
  <ItemGroup>
    <PackageReference Include="Sample.Package" Version="2.0.0" />
  </ItemGroup>
</Project>"#,
    )
    .expect("write csproj");

    let result = process_nuspec(&nuspec_path, temp.path(), false).expect("process");
    assert_eq!(result.status, ProcessStatus::Completed);
    assert!(result.comparison.is_some());
    assert!(result.group_comparisons.is_empty());
    assert_eq!(
        support::dependency_versions(&nuspec_path, "Sample.Package"),
        vec!["2.0.0".to_string()]
    );

    let xml = fs::read_to_string(&nuspec_path).expect("read");
    assert!(!xml.contains("targetFramework"));
}

#[test]
fn process_flat_syncs_when_csproj_has_no_target_framework_metadata() {
    let temp = tempfile::tempdir().expect("tempdir");
    let nuspec_path = temp.path().join("Sample.nuspec");
    fs::write(
        &nuspec_path,
        r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
  <metadata>
    <id>Sample</id>
    <version>1.0.0</version>
    <dependencies>
      <dependency id="Sample.Package" version="1.0.0" />
    </dependencies>
  </metadata>
</package>"#,
    )
    .expect("write nuspec");
    fs::write(
        temp.path().join("Sample.csproj"),
        r#"<Project Sdk="Microsoft.NET.Sdk">
  <ItemGroup>
    <PackageReference Include="Sample.Package" Version="2.0.0" />
  </ItemGroup>
</Project>"#,
    )
    .expect("write csproj");

    let result = process_nuspec(&nuspec_path, temp.path(), false).expect("process");
    assert_eq!(result.status, ProcessStatus::Completed);
    assert!(result.group_comparisons.is_empty());
    let comparison = result.comparison.expect("flat comparison");
    assert_eq!(
        comparison.updated_references,
        vec![Dependency::new("Sample.Package", "2.0.0")]
    );
    assert_eq!(
        support::dependency_versions(&nuspec_path, "Sample.Package"),
        vec!["2.0.0".to_string()]
    );
}

#[test]
fn process_flat_dependencies_multi_tfm_rewrites_as_groups() {
    let temp = tempfile::tempdir().expect("tempdir");
    let nuspec_path = temp.path().join("Sample.nuspec");
    fs::write(
        &nuspec_path,
        r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
  <metadata>
    <id>Sample</id>
    <version>1.0.0</version>
    <dependencies>
      <dependency id="Sample.Package" version="1.0.0" />
    </dependencies>
  </metadata>
</package>"#,
    )
    .expect("write nuspec");
    fs::write(
        temp.path().join("Sample.csproj"),
        r#"<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup><TargetFrameworks>net8.0;net9.0</TargetFrameworks></PropertyGroup>
  <PropertyGroup Condition="'$(TargetFramework)' == 'net8.0'"><Pkg>8.0.0</Pkg></PropertyGroup>
  <PropertyGroup Condition="'$(TargetFramework)' == 'net9.0'"><Pkg>9.0.0</Pkg></PropertyGroup>
  <ItemGroup>
    <PackageReference Include="Sample.Package" Version="$(Pkg)" />
  </ItemGroup>
</Project>"#,
    )
    .expect("write csproj");

    let result = process_nuspec(&nuspec_path, temp.path(), false).expect("process");
    assert_eq!(result.status, ProcessStatus::Completed);
    assert!(result.comparison.is_none());
    assert_eq!(result.group_comparisons.len(), 2);

    assert_eq!(
        support::dependency_version_in_group(&nuspec_path, "net8.0", "Sample.Package"),
        Some("8.0.0".to_string())
    );
    assert_eq!(
        support::dependency_version_in_group(&nuspec_path, "net9.0", "Sample.Package"),
        Some("9.0.0".to_string())
    );
}

#[test]
fn process_flat_multi_tfm_reports_deleted_orphan_from_flat_baseline() {
    let temp = tempfile::tempdir().expect("tempdir");
    let nuspec_path = temp.path().join("Sample.nuspec");
    fs::write(
        &nuspec_path,
        r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
  <metadata>
    <id>Sample</id>
    <version>1.0.0</version>
    <dependencies>
      <dependency id="Sample.Package" version="1.0.0" />
      <dependency id="Old.Package" version="0.9.0" />
    </dependencies>
  </metadata>
</package>"#,
    )
    .expect("write nuspec");
    fs::write(
        temp.path().join("Sample.csproj"),
        r#"<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup><TargetFrameworks>net8.0;net9.0</TargetFrameworks></PropertyGroup>
  <ItemGroup>
    <PackageReference Include="Sample.Package" Version="2.0.0" />
  </ItemGroup>
</Project>"#,
    )
    .expect("write csproj");

    let dry_run = process_nuspec(&nuspec_path, temp.path(), true).expect("dry-run");
    assert_eq!(dry_run.status, ProcessStatus::Completed);
    let dry_comparison = dry_run.comparison.expect("flat baseline comparison");
    assert_eq!(
        dry_comparison.deleted_references,
        vec![Dependency::new("Old.Package", "0.9.0")]
    );
    assert_eq!(dry_run.group_comparisons.len(), 2);
    assert!(support::contains_dependency(&nuspec_path, "Old.Package"));

    let result = process_nuspec(&nuspec_path, temp.path(), false).expect("process");
    assert_eq!(result.status, ProcessStatus::Completed);
    let comparison = result.comparison.expect("flat baseline comparison");
    assert_eq!(
        comparison.deleted_references,
        vec![Dependency::new("Old.Package", "0.9.0")]
    );
    assert_eq!(result.group_comparisons.len(), 2);
    assert!(!support::contains_dependency(&nuspec_path, "Old.Package"));
    assert_eq!(
        support::dependency_version_in_group(&nuspec_path, "net8.0", "Sample.Package"),
        Some("2.0.0".to_string())
    );
}

#[test]
fn process_empty_dependencies_creates_groups_for_all_target_frameworks() {
    let temp = tempfile::tempdir().expect("tempdir");
    let nuspec_path = temp.path().join("Cross.Messaging.nuspec");
    fs::write(
        &nuspec_path,
        r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2012/06/nuspec.xsd">
  <metadata>
    <id>Cross.Messaging</id>
    <version>1.0.0</version>
    <authors>test</authors>
    <description>empty deps</description>
    <dependencies>
    </dependencies>
  </metadata>
</package>"#,
    )
    .expect("write nuspec");
    fs::copy(
        support::test_data_dir().join("Cross.Messaging.csproj"),
        temp.path().join("Cross.Messaging.csproj"),
    )
    .expect("copy csproj");

    let result = process_nuspec(&nuspec_path, temp.path(), false).expect("process");
    assert_eq!(result.status, ProcessStatus::Completed);
    assert!(result.comparison.is_none());
    assert_eq!(result.group_comparisons.len(), 6);
    assert_eq!(
        result
            .group_comparisons
            .iter()
            .map(|group| group.target_framework.as_str())
            .collect::<Vec<_>>(),
        vec![
            "netstandard2.1",
            "net6.0",
            "net7.0",
            "net8.0",
            "net9.0",
            "net10.0"
        ]
    );

    let xml = fs::read_to_string(&nuspec_path).expect("read nuspec");
    let document = Document::parse(&xml).expect("parse nuspec");
    let flat_under_dependencies = document.descendants().any(|node| {
        node.tag_name().name() == "dependency"
            && node
                .parent()
                .is_some_and(|parent| parent.tag_name().name() == "dependencies")
    });
    assert!(
        !flat_under_dependencies,
        "empty <dependencies> must not become a flat list"
    );

    assert_eq!(
        support::dependency_version_in_group(
            &nuspec_path,
            "netstandard2.1",
            "Microsoft.Extensions.Configuration"
        ),
        Some("8.0.0".to_string())
    );
    assert_eq!(
        support::dependency_version_in_group(
            &nuspec_path,
            "net9.0",
            "Microsoft.Extensions.Configuration"
        ),
        Some("9.0.15".to_string())
    );
    assert_eq!(
        support::dependency_version_in_group(
            &nuspec_path,
            "net10.0",
            "Microsoft.Extensions.Configuration"
        ),
        Some("10.0.7".to_string())
    );
    assert_eq!(
        support::dependency_version_in_group(
            &nuspec_path,
            "net7.0",
            "Microsoft.Extensions.Configuration.Binder"
        ),
        Some("8.0.2".to_string())
    );
    assert_eq!(
        support::dependency_version_in_group(
            &nuspec_path,
            "net9.0",
            "Microsoft.Extensions.Configuration.Binder"
        ),
        None
    );
}

#[test]
fn process_empty_dependencies_dry_run_does_not_write_groups() {
    let temp = tempfile::tempdir().expect("tempdir");
    let nuspec_path = temp.path().join("Cross.Messaging.nuspec");
    let original = r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2012/06/nuspec.xsd">
  <metadata>
    <id>Cross.Messaging</id>
    <version>1.0.0</version>
    <authors>test</authors>
    <description>empty deps</description>
    <dependencies>
    </dependencies>
  </metadata>
</package>"#;
    fs::write(&nuspec_path, original).expect("write nuspec");
    fs::copy(
        support::test_data_dir().join("Cross.Messaging.csproj"),
        temp.path().join("Cross.Messaging.csproj"),
    )
    .expect("copy csproj");

    let result = process_nuspec(&nuspec_path, temp.path(), true).expect("process");
    assert_eq!(result.status, ProcessStatus::Completed);
    assert_eq!(result.group_comparisons.len(), 6);

    let after = fs::read_to_string(&nuspec_path).expect("read after");
    assert_eq!(after, original);
    assert!(!after.contains("targetFramework"));
}

#[test]
fn process_updates_group_dependencies_for_target_framework() {
    let temp = tempfile::tempdir().expect("tempdir");
    let nuspec_path = temp.path().join("Sample.nuspec");
    fs::write(
        &nuspec_path,
        r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://schemas.microsoft.com/packaging/2010/07/nuspec.xsd">
  <metadata>
    <id>Sample</id>
    <version>1.0.0</version>
    <dependencies>
      <group targetFramework="net8.0">
        <dependency id="Grouped.Package" version="1.0.0" />
      </group>
    </dependencies>
  </metadata>
</package>"#,
    )
    .expect("write nuspec");
    fs::write(
        temp.path().join("Sample.csproj"),
        r#"<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup><TargetFrameworks>net8.0;net9.0</TargetFrameworks></PropertyGroup>
  <ItemGroup>
    <PackageReference Include="Grouped.Package" Version="4.0.0" />
  </ItemGroup>
</Project>"#,
    )
    .expect("write csproj");

    let result = process_nuspec(&nuspec_path, temp.path(), false).expect("process");
    assert_eq!(result.status, ProcessStatus::Completed);
    assert_eq!(result.group_comparisons.len(), 1);
    assert_eq!(
        result.group_comparisons[0].comparison.updated_references,
        vec![Dependency::new("Grouped.Package", "4.0.0")]
    );
    assert_eq!(
        support::dependency_version_in_group(&nuspec_path, "net8.0", "Grouped.Package"),
        Some("4.0.0".to_string())
    );
}
