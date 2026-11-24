//! T3-10（002 §13.5）：阶段 3 全夹具迁移与迁移后互逆验收。

use verilite_core::{validate::check_all, LoadError, Project, Severity};
use verilite_tests::fixture::{lut_fixtures, structural_fixtures};
use verilite_tests::roundtrip::{assert_round_trip, export_and_import};

fn all_fixtures() -> Vec<verilite_tests::fixture::StructuralFixture> {
    structural_fixtures()
        .into_iter()
        .chain(lut_fixtures())
        .collect()
}

fn v1_json(project: &Project) -> (String, String) {
    let current_json = project.to_json().unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&current_json).unwrap();
    value["version"] = serde_json::Value::from(1);
    (current_json, serde_json::to_string(&value).unwrap())
}

#[test]
fn all_34_fixtures_reject_v1_loading_and_migrate_without_changing_serialized_structure() {
    assert_eq!(Project::current_version(), 2);
    let fixtures = all_fixtures();
    assert_eq!(fixtures.len(), 34);

    for fixture in fixtures {
        let (current_json, source_json) = v1_json(&fixture.project);
        assert!(
            matches!(
                Project::from_json(&source_json),
                Err(LoadError::VersionMismatch {
                    found: 1,
                    expected: 2
                })
            ),
            "{} / {} must require explicit migration",
            fixture.kind,
            fixture.name
        );

        let migrated = Project::migrate_v1_to_v2(&source_json).unwrap_or_else(|error| {
            panic!(
                "{} / {} must migrate: {error:?}",
                fixture.kind, fixture.name
            )
        });
        assert_eq!(migrated.project.version, 2);
        assert_eq!(migrated.diagnostics, check_all(&migrated.project));
        assert!(migrated
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != Severity::Error));
        assert_eq!(
            migrated.project.to_json().unwrap(),
            current_json,
            "{} / {} migration must only change the version field",
            fixture.kind,
            fixture.name
        );
    }
}

#[test]
fn every_migrated_fixture_still_exports_and_imports() {
    for fixture in structural_fixtures() {
        let (_, source_json) = v1_json(&fixture.project);
        let migrated = Project::migrate_v1_to_v2(&source_json).unwrap();
        assert_round_trip(&migrated.project);
    }
    for fixture in lut_fixtures() {
        let (_, source_json) = v1_json(&fixture.project);
        let migrated = Project::migrate_v1_to_v2(&source_json).unwrap();
        export_and_import(&migrated.project);
    }
}

#[test]
fn migration_rejects_every_non_v1_source_version_for_every_fixture() {
    for fixture in all_fixtures() {
        let (current_json, _) = v1_json(&fixture.project);
        for found in [0, 2, 3, u32::MAX] {
            let mut value: serde_json::Value = serde_json::from_str(&current_json).unwrap();
            value["version"] = serde_json::Value::from(found);
            let source_json = serde_json::to_string(&value).unwrap();
            assert!(
                matches!(
                    Project::migrate_v1_to_v2(&source_json),
                    Err(LoadError::VersionMismatch {
                        found: actual,
                        expected: 1
                    }) if actual == found
                ),
                "{} / {} must reject source version {found}",
                fixture.kind,
                fixture.name
            );
        }
    }
}

#[test]
fn migration_keeps_json_errors_and_revalidates_the_migrated_project() {
    assert!(matches!(
        Project::migrate_v1_to_v2("{"),
        Err(LoadError::Json(_))
    ));
    assert!(matches!(
        Project::migrate_v1_to_v2(r#"{"root":0,"graphs":{},"next_graph_id":0}"#),
        Err(LoadError::Json(_))
    ));

    let fixture = structural_fixtures().into_iter().next().unwrap();
    let (_, source_json) = v1_json(&fixture.project);
    let mut value: serde_json::Value = serde_json::from_str(&source_json).unwrap();
    value["next_graph_id"] = serde_json::Value::from(0);
    let invalid_v1 = serde_json::to_string(&value).unwrap();
    match Project::migrate_v1_to_v2(&invalid_v1) {
        Err(LoadError::InvalidProject(diagnostics)) => {
            assert!(diagnostics
                .iter()
                .any(|diagnostic| diagnostic.severity == Severity::Error));
        }
        other => panic!("migration must reject an invalid project, got {other:?}"),
    }
}
