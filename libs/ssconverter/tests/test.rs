#[cfg(test)]
mod tests {
    use rayon::prelude::*;
    use ssconverter::{BinaryKind, ConvertedFiles, ConverterConfig, ConverterError, convert_sspj_to_ssab_files};
    use std::path::{Path, PathBuf};

    static TARGET_SSPJ_FILES: [&str; 5] = ["tests/ParticleEffect/ParticleEffect.sspj", "tests/allAttributeV7/allAttributeV7.sspj", "tests/allPartsV7/allPartsV7.sspj", "tests/overall/overall.sspj", "tests/Doll/Doll.sspj"];

    fn get_test_base_path() -> PathBuf {
        std::env::current_dir().expect("Failed to get the current directory").ancestors().nth(2).expect("Failed to get the base directory").to_path_buf()
    }

    #[test]
    fn test_convert_ssab() {
        TARGET_SSPJ_FILES.par_iter().for_each(|&f| {
            let p = Path::new(f);
            let sspj_path = get_test_base_path().join(p);

            // Create a temporary output directory in target
            let out_dir = get_test_base_path().join("target").join("ssab_test_output").join(p.file_stem().unwrap());
            if out_dir.exists() {
                let _ = std::fs::remove_dir_all(&out_dir);
            }
            std::fs::create_dir_all(&out_dir).unwrap();

            let mut config = ConverterConfig::default();
            config.output = Some(out_dir.as_os_str().to_os_string());

            let r = convert_sspj_to_ssab_files(&sspj_path, &config, &|_msg: &str| {});
            match r {
                Ok(_) => {}
                Err(e) => panic!("{:?}", e),
            }
        });
    }

    /// Every emitted pack carries its schema version *in the bytes*.
    ///
    /// Neither `version` field declares a FlatBuffers default, so an absent one
    /// reads back as `0` and this comparison fails.
    #[test]
    fn an_emitted_pack_carries_its_schema_version() {
        let out_dir = get_test_base_path().join("target").join("ssab_version_test_output");
        if out_dir.exists() {
            std::fs::remove_dir_all(&out_dir).unwrap();
        }

        let mut checked = 0;
        for &f in TARGET_SSPJ_FILES.iter() {
            let p = Path::new(f);
            let pack_dir = out_dir.join(p.file_stem().unwrap());
            std::fs::create_dir_all(&pack_dir).unwrap();

            let mut config = ConverterConfig::default();
            config.output = Some(pack_dir.as_os_str().to_os_string());
            convert_sspj_to_ssab_files(&get_test_base_path().join(p), &config, &|_msg: &str| {}).expect("conversion failed");

            for entry in std::fs::read_dir(&pack_dir).unwrap() {
                let path = entry.unwrap().path();
                let buf = match path.extension().and_then(|e| e.to_str()) {
                    Some("ssab") | Some("ssqb") => std::fs::read(&path).unwrap(),
                    _ => continue,
                };
                let got = match path.extension().unwrap().to_str().unwrap() {
                    "ssab" => ssab::ssab::ss::format::root_as_ss_anime_binary(&buf).expect("not a readable .ssab").version(),
                    _ => ssab::ssqb::ss::format::root_as_ss_sequence_binary(&buf).expect("not a readable .ssqb").version(),
                };
                let want = match path.extension().unwrap().to_str().unwrap() {
                    "ssab" => ssab::SSAB_SCHEMA_VERSION,
                    _ => ssab::SSQB_SCHEMA_VERSION,
                };
                assert_eq!(got, want, "{} carries version {got}, expected {want}", path.display());
                checked += 1;
            }
        }
        assert!(checked > 0, "no packs were emitted, so nothing was checked");
    }

    /// The log says what each written binary holds, by full path: the animation names
    /// of an `.ssab`, the sequence names of an `.ssqb`. A script or a coding assistant
    /// reads the names to play from there instead of from the project's XML.
    #[test]
    fn the_log_names_what_each_written_binary_holds() {
        let out_dir = get_test_base_path().join("target").join("ssab_contents_test_output");
        if out_dir.exists() {
            std::fs::remove_dir_all(&out_dir).unwrap();
        }
        std::fs::create_dir_all(&out_dir).unwrap();

        let mut config = ConverterConfig::default();
        config.output = Some(out_dir.as_os_str().to_os_string());
        let log = std::sync::Mutex::new(Vec::new());
        convert_sspj_to_ssab_files(&get_test_base_path().join("tests/Ringo/Ringo.sspj"), &config, &|msg: &str| log.lock().unwrap().push(msg.to_string())).expect("conversion failed");
        let log = log.into_inner().unwrap();

        let mut checked = 0;
        for entry in std::fs::read_dir(&out_dir).unwrap() {
            let path = entry.unwrap().path();
            let buf = match path.extension().and_then(|e| e.to_str()) {
                Some("ssab") | Some("ssqb") => std::fs::read(&path).unwrap(),
                _ => continue,
            };
            let (kind, names) = match path.extension().unwrap().to_str().unwrap() {
                "ssab" => ("animations", ssab::ssab::ss::format::root_as_ss_anime_binary(&buf).expect("not a readable .ssab").animations().iter().map(|a| a.name().to_string()).collect::<Vec<_>>()),
                _ => ("sequences", ssab::ssqb::ss::format::root_as_ss_sequence_binary(&buf).expect("not a readable .ssqb").sequence_list().iter().map(|s| s.name().to_string()).collect::<Vec<_>>()),
            };
            assert!(!names.is_empty(), "{} holds no {kind}, so the fixture no longer exercises the list", path.display());
            let want = format!("Wrote {} ({kind}: {})", path.display(), names.join(", "));
            assert!(log.contains(&want), "the log has no line {want:?}:\n{log:#?}");
            checked += 1;
        }
        assert!(checked >= 2, "expected an .ssab and an .ssqb, checked {checked}");
    }

    /// The return value lists what the call wrote, so a caller does not read it back
    /// from the log or the directory.
    #[test]
    fn the_return_value_says_what_was_written() {
        let out_dir = get_test_base_path().join("target").join("ssab_return_value_test_output");
        if out_dir.exists() {
            std::fs::remove_dir_all(&out_dir).unwrap();
        }
        let sspj = get_test_base_path().join("tests/Ringo/Ringo.sspj");
        let mut config = ConverterConfig::default();
        config.output = Some(out_dir.as_os_str().to_os_string());
        let files = convert_sspj_to_ssab_files(&sspj, &config, &|_msg: &str| {}).expect("conversion failed");

        assert_eq!(files.output_dir, out_dir);
        let mut on_disk = std::fs::read_dir(&out_dir).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).filter(|name| name.ends_with(".ssab") || name.ends_with(".ssqb")).collect::<Vec<_>>();
        on_disk.sort();
        assert_eq!(files.binaries.iter().map(|binary| binary.file_name.clone()).collect::<Vec<_>>(), on_disk, "every binary written, by file name");
        for binary in &files.binaries {
            let buf = std::fs::read(out_dir.join(&binary.file_name)).unwrap();
            let names = match binary.kind {
                BinaryKind::Ssab => ssab::ssab::ss::format::root_as_ss_anime_binary(&buf).expect("not a readable .ssab").animations().iter().map(|a| a.name().to_string()).collect::<Vec<_>>(),
                BinaryKind::Ssqb => ssab::ssqb::ss::format::root_as_ss_sequence_binary(&buf).expect("not a readable .ssqb").sequence_list().iter().map(|s| s.name().to_string()).collect::<Vec<_>>(),
                _ => unreachable!("a kind this test does not know"),
            };
            assert_eq!(binary.names, names, "{}", binary.file_name);
        }
        assert!(files.binaries.iter().any(|binary| binary.kind == BinaryKind::Ssqb), "the fixture no longer has a sequence");
        assert_eq!(files.assets, vec![PathBuf::from("Ringo.png")]);
        assert!(out_dir.join(&files.assets[0]).exists());

        config.convert_config.embedded = true;
        let embedded = convert_sspj_to_ssab_files(&sspj, &config, &|_msg: &str| {}).expect("conversion failed");
        assert!(embedded.assets.is_empty(), "an embedded conversion copies no asset: {:?}", embedded.assets);
    }

    /// The output can be the project's own folder, where the assets already are. They
    /// stay as they were, and a read-only one does not stop the conversion.
    #[test]
    fn an_output_in_the_project_leaves_its_assets_alone() {
        let project = get_test_base_path().join("target").join("ssab_in_place_test_output");
        if project.exists() {
            std::fs::remove_dir_all(&project).unwrap();
        }
        std::fs::create_dir_all(&project).unwrap();
        for entry in std::fs::read_dir(get_test_base_path().join("tests/Ringo")).unwrap() {
            let path = entry.unwrap().path();
            if path.is_file() {
                std::fs::copy(&path, project.join(path.file_name().unwrap())).unwrap();
            }
        }

        let image = project.join("Ringo.png");
        let authored = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
        std::fs::File::options().write(true).open(&image).unwrap().set_modified(authored).unwrap();
        let before = std::fs::read(&image).unwrap();
        let writable = image.metadata().unwrap().permissions();
        let mut read_only = writable.clone();
        read_only.set_readonly(true);
        std::fs::set_permissions(&image, read_only).unwrap();

        let mut config = ConverterConfig::default();
        config.output = Some(project.as_os_str().to_os_string());
        let converted = convert_sspj_to_ssab_files(&project.join("Ringo.sspj"), &config, &|_msg: &str| {});

        let modified = image.metadata().unwrap().modified().unwrap();
        let after = std::fs::read(&image).unwrap();
        std::fs::set_permissions(&image, writable).unwrap();

        converted.expect("conversion failed");
        assert!(project.join("Ringo.ssab").exists());
        assert_eq!(modified, authored);
        assert_eq!(after, before);
    }

    /// Copies `tests/<project>` to a scratch folder named for the test, next to
    /// which nothing else lives, and returns the copy.
    fn copy_of(project: &str, test: &str) -> PathBuf {
        fn copy(from: &Path, to: &Path) {
            std::fs::create_dir_all(to).unwrap();
            for entry in std::fs::read_dir(from).unwrap() {
                let entry = entry.unwrap();
                let to = to.join(entry.file_name());
                if entry.path().is_dir() { copy(&entry.path(), &to) } else { std::fs::copy(entry.path(), &to).map(|_| ()).unwrap() }
            }
        }
        let scratch = get_test_base_path().join("target").join(test);
        if scratch.exists() {
            std::fs::remove_dir_all(&scratch).unwrap();
        }
        copy(&get_test_base_path().join("tests").join(project), &scratch.join(project));
        scratch.join(project)
    }

    fn edit(file: &Path, from: &str, to: &str) {
        let text = std::fs::read_to_string(file).unwrap();
        assert!(text.contains(from), "{} does not hold {from:?}", file.display());
        std::fs::write(file, text.replace(from, to)).unwrap();
    }

    fn convert_to(sspj: &Path, output: Option<&Path>, embedded: bool) -> Result<ConvertedFiles, ConverterError> {
        let mut config = ConverterConfig::default();
        config.output = output.map(|o| o.as_os_str().to_os_string());
        config.convert_config.embedded = embedded;
        convert_sspj_to_ssab_files(sspj, &config, &|_msg: &str| {})
    }

    /// An image can sit in the project and still be named by a path that leaves
    /// the image folder. The copy keeps that path, so it would land beside the output.
    #[test]
    fn an_asset_is_not_copied_out_of_the_output() {
        let project = copy_of("Ringo", "ssab_escaping_asset_test_output");
        std::fs::create_dir_all(project.join("images")).unwrap();
        std::fs::create_dir_all(project.join("tex")).unwrap();
        std::fs::rename(project.join("Ringo.png"), project.join("tex/Ringo.png")).unwrap();
        edit(&project.join("Ringo.ssce"), "<imagePath>Ringo.png", "<imagePath>../tex/Ringo.png");
        edit(&project.join("Ringo.sspj"), "<imageBaseDirectory></imageBaseDirectory>", "<imageBaseDirectory>images</imageBaseDirectory>");
        let sspj = project.join("Ringo.sspj");
        let deploy = project.parent().unwrap().join("deploy");

        let e = convert_to(&sspj, Some(&deploy.join("out")), false).expect_err("the image would be written to deploy/tex");
        assert!(e.to_string().contains("../tex/Ringo.png"), "{e}");
        assert!(!deploy.join("tex").exists());
        assert_eq!(std::fs::read_dir(deploy.join("out")).unwrap().count(), 0, "nothing is written for a conversion that fails");

        // Embedded, it is not copied at all. Next to the project the path names the
        // image itself, and there is nothing to write.
        convert_to(&sspj, Some(&deploy.join("embedded")), true).expect("an embedded conversion copies nothing");
        convert_to(&sspj, None, false).expect("the image is already where the path leads");
        assert!(!deploy.join("tex").exists());
    }

    /// A bitmap font's page images are held to the project like every other image.
    #[test]
    fn a_font_page_outside_the_project_is_refused() {
        let project = copy_of("allPartsV7", "ssab_font_page_test_output");
        let scratch = project.parent().unwrap().to_path_buf();
        std::fs::rename(project.join("font/RoundedMPlus_0.png"), scratch.join("outside.png")).unwrap();
        edit(&project.join("font/RoundedMPlus.fnt"), "RoundedMPlus_0.png", "../../outside.png");
        let sspj = std::fs::read_dir(&project).unwrap().map(|e| e.unwrap().path()).find(|p| p.extension().is_some_and(|e| e == "sspj")).unwrap();
        for embedded in [false, true] {
            let e = convert_to(&sspj, Some(&scratch.join("a/b")), embedded).expect_err("the page image is outside the project");
            assert!(e.to_string().contains("outside.png"), "{e}");
        }
        assert!(!scratch.join("a/outside.png").exists());
    }

    /// `canvas_size` is the authored canvas, not the canvas minus the pivot. A pivot
    /// of `0 -0.5` is the ordinary way to author a character standing on the ground,
    /// which is why `Doll` and `ParticleEffect` both carry one.
    #[test]
    fn canvas_size_is_independent_of_the_pivot() {
        let out_dir = get_test_base_path().join("target").join("ssab_canvas_test_output");
        if out_dir.exists() {
            std::fs::remove_dir_all(&out_dir).unwrap();
        }

        let mut checked = 0;
        let mut saw_offset_pivot = false;
        for &f in TARGET_SSPJ_FILES.iter() {
            let p = Path::new(f);
            let pack_dir = out_dir.join(p.file_stem().unwrap());
            std::fs::create_dir_all(&pack_dir).unwrap();

            let mut config = ConverterConfig::default();
            config.output = Some(pack_dir.as_os_str().to_os_string());
            convert_sspj_to_ssab_files(&get_test_base_path().join(p), &config, &|_msg: &str| {}).expect("conversion failed");

            for entry in std::fs::read_dir(&pack_dir).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().and_then(|e| e.to_str()) != Some("ssab") {
                    continue;
                }
                let buf = std::fs::read(&path).unwrap();
                let pack = ssab::ssab::ss::format::root_as_ss_anime_binary(&buf).expect("not a readable .ssab");
                for anim in pack.animations() {
                    let canvas = anim.canvas_size();
                    let pivot = anim.pivot();
                    assert_eq!(canvas.v1(), canvas.v1().trunc(), "{} / {} has a fractional canvas width {}", path.display(), anim.name(), canvas.v1());
                    assert_eq!(canvas.v2(), canvas.v2().trunc(), "{} / {} has a fractional canvas height {}", path.display(), anim.name(), canvas.v2());
                    assert!(canvas.v1() > 0.0 && canvas.v2() > 0.0, "{} / {} has an empty canvas", path.display(), anim.name());
                    saw_offset_pivot |= pivot.v1() != 0.0 || pivot.v2() != 0.0;
                    checked += 1;
                }
            }
        }
        assert!(checked > 0, "no animations were emitted, so nothing was checked");
        assert!(saw_offset_pivot, "no animation carried a non-zero pivot, so the fixture no longer exercises the case");
    }
}
