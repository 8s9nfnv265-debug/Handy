import React, { useState } from "react";
import { useTranslation } from "react-i18next";
import { commands } from "@/bindings";
import type { StyleApp } from "@/bindings";
import { useSettings } from "../../../hooks/useSettings";
import { SettingsGroup } from "../../ui/SettingsGroup";
import { SettingContainer } from "../../ui/SettingContainer";
import { ToggleSwitch } from "../../ui/ToggleSwitch";
import { Dropdown } from "../../ui/Dropdown";
import { Button } from "../../ui/Button";
import { ShortcutInput } from "../ShortcutInput";

/**
 * Casual vs formal dictation: the toggle, its shortcut, and the apps that
 * are always casual in Auto mode.
 */
export const StyleSettings: React.FC = () => {
  const { t } = useTranslation();
  const { getSetting, updateSetting, isUpdating } = useSettings();
  const [runningApps, setRunningApps] = useState<StyleApp[]>([]);

  const mode = getSetting("style_mode") ?? "auto";
  const apps = getSetting("casual_apps") ?? [];

  const loadRunningApps = async () => {
    try {
      setRunningApps(await commands.listRunningApps());
    } catch {
      setRunningApps([]);
    }
  };

  const addable = runningApps.filter(
    (app) => !apps.some((a) => a.bundle_id === app.bundle_id),
  );

  const addApp = (bundleId: string) => {
    const app = runningApps.find((a) => a.bundle_id === bundleId);
    if (!app) return;
    updateSetting("casual_apps", [...apps, app]);
  };

  const removeApp = (bundleId: string) => {
    updateSetting(
      "casual_apps",
      apps.filter((a) => a.bundle_id !== bundleId),
    );
  };

  return (
    <div className="max-w-3xl w-full mx-auto space-y-6">
      <SettingsGroup title={t("settings.style.title")}>
        <ToggleSwitch
          checked={mode === "casual_everywhere"}
          onChange={(on) =>
            updateSetting("style_mode", on ? "casual_everywhere" : "auto")
          }
          isUpdating={isUpdating("style_mode")}
          label={t("settings.style.everywhere.label")}
          description={t("settings.style.everywhere.description")}
          descriptionMode="tooltip"
          grouped={true}
        />
        <ShortcutInput shortcutId="toggle_casual" grouped={true} />
        <ToggleSwitch
          checked={getSetting("formal_polish") ?? true}
          onChange={(on) => updateSetting("formal_polish", on)}
          isUpdating={isUpdating("formal_polish")}
          label={t("settings.style.polish.label")}
          description={t("settings.style.polish.description")}
          descriptionMode="tooltip"
          grouped={true}
        />
      </SettingsGroup>

      <SettingsGroup title={t("settings.style.apps.title")}>
        <SettingContainer
          title={t("settings.style.apps.add")}
          description={t("settings.style.apps.description")}
          descriptionMode="tooltip"
          grouped={true}
        >
          <Dropdown
            options={addable.map((app) => ({
              value: app.bundle_id,
              label: app.name,
            }))}
            selectedValue={null}
            onSelect={addApp}
            onOpen={loadRunningApps}
            placeholder={t("settings.style.apps.placeholder")}
            disabled={isUpdating("casual_apps")}
          />
        </SettingContainer>
        {apps.length === 0 ? (
          <div className="px-4 py-3 text-sm text-mid-gray">
            {t("settings.style.apps.empty")}
          </div>
        ) : (
          apps.map((app) => (
            <div
              key={app.bundle_id}
              className="flex items-center justify-between px-4 py-2"
            >
              <div className="flex flex-col">
                <span className="text-sm">{app.name}</span>
                <span className="text-xs text-mid-gray">{app.bundle_id}</span>
              </div>
              <Button
                variant="secondary"
                size="sm"
                onClick={() => removeApp(app.bundle_id)}
                disabled={isUpdating("casual_apps")}
              >
                {t("settings.style.apps.remove")}
              </Button>
            </div>
          ))
        )}
      </SettingsGroup>
    </div>
  );
};
