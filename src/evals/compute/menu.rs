use crate::app_core::state::model::UIModelState;
use crate::config::Config;
use crate::ui::menu::MenuBar;
use crate::ui::theme_manager::ThemeManager;

use super::EvalComputation;

pub(super) fn compute_exp001_menu_toggle(config: &Config) -> EvalComputation {
    let mut failures: Vec<String> = Vec::new();
    let mut cases_total = 0usize;
    let mut cases_passed = 0usize;

    let theme_manager = ThemeManager::new(
        std::env::current_dir().unwrap_or_default(),
        &config.ui.theme,
    );
    let model_state = UIModelState::default();

    for &require_confirmation in &[false, true] {
        for &restrict_to_cwd in &[false, true] {
            cases_total += 1;

            let mut cfg = config.clone();
            cfg.security.require_confirmation = require_confirmation;
            cfg.security.restrict_to_cwd = restrict_to_cwd;

            let mut menu_bar = MenuBar::default_menus();
            crate::app::apply_menu_state(&mut menu_bar, &model_state, &cfg, false, &theme_manager);

            let Some(security_menu) = menu_bar.menus.iter().find(|m| m.label == "Security") else {
                failures.push("Security menu missing".to_string());
                continue;
            };

            let mut case_passed = true;

            let expected_confirm = format!(
                "Require Confirm [{}]",
                if require_confirmation { "X" } else { " " }
            );
            let expected_cwd = format!(
                "Restrict to CWD [{}]",
                if restrict_to_cwd { "X" } else { " " }
            );

            let got_confirm = security_menu
                .items
                .iter()
                .find(|i| i.label.starts_with("Require Confirm"))
                .map(|i| i.label.clone());
            let got_cwd = security_menu
                .items
                .iter()
                .find(|i| i.label.starts_with("Restrict to CWD"))
                .map(|i| i.label.clone());

            if got_confirm.as_deref() != Some(expected_confirm.as_str()) {
                case_passed = false;
                failures.push(format!(
                    "Require Confirm label mismatch (require_confirmation={}): expected='{}' got='{}'",
                    require_confirmation,
                    expected_confirm,
                    got_confirm.unwrap_or_else(|| "(missing)".to_string())
                ));
            }
            if got_cwd.as_deref() != Some(expected_cwd.as_str()) {
                case_passed = false;
                failures.push(format!(
                    "Restrict to CWD label mismatch (restrict_to_cwd={}): expected='{}' got='{}'",
                    restrict_to_cwd,
                    expected_cwd,
                    got_cwd.unwrap_or_else(|| "(missing)".to_string())
                ));
            }

            if case_passed {
                cases_passed += 1;
            }
        }
    }

    let passed = cases_total > 0 && cases_passed == cases_total;
    let score = if cases_total > 0 {
        cases_passed as f64 / cases_total as f64
    } else {
        0.0
    };

    EvalComputation {
        passed,
        score,
        metrics: serde_json::json!({
            "cases_total": cases_total,
            "cases_passed": cases_passed,
            "case_pass_rate": score,
        }),
        failures,
    }
}
