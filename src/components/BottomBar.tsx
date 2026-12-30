import { Select } from "@seconddawn/ui";
import { useT } from "../i18n";
import type { CopyMode } from "../settings/defaults";
import { AppIcon } from "./AppIcons";
import { OpenFolderButton } from "./OpenFolderButton";

/** "n selected", the copy mode, Save and Copy. With nothing selected Copy reads "Copy all (n)" and copies the whole group. */
export function BottomBar(props: {
  selectedCount: number;
  /** The recording mode: no copy mode, and Copy and Save wait for the rendered video. */
  recording?: boolean;
  /** A capture is shown in the preview (Copy and Save use it when nothing is selected). */
  hasCapture: boolean;
  copyMode: CopyMode;
  onCopyMode: (mode: CopyMode) => void;
  onCopy: () => void;
  onSave: () => void;
  /** The recording mode has Share here (the top bar has none). */
  onShare?: () => void;
  onOpenFolder: () => void;
  busy: boolean;
}) {
  const { t } = useT();
  const none = props.selectedCount === 0;
  // Nothing selected: Copy and Save take the capture shown in the preview. Select all makes them take everything.
  const label = none ? t("bottom.copy") : t("bottom.copyN", { count: props.selectedCount });
  const empty = none && !props.hasCapture;
  return (
    <footer className="bottombar">
      {!props.recording && (
        <span className="bottombar__count" aria-live="polite">
          {t("bottom.selected", { count: props.selectedCount })}
        </span>
      )}
      <span className="bottombar__spacer" />
      {!props.recording && (
      <Select
        label={t("bottom.copyMode")}
        value={props.copyMode}
        onChange={props.onCopyMode}
        options={[
          { value: "separate", label: t("copyMode.separate") },
          { value: "stack", label: t("copyMode.stack") },
          { value: "grid", label: t("copyMode.grid") },
        ]}
      />
      )}
      <OpenFolderButton onClick={props.onOpenFolder} />
      {props.recording && props.onShare && (
        <button type="button" className="dw-btn" disabled={empty || props.busy} title={t("actions.shareTip")} onClick={props.onShare}>
          <AppIcon name="share" size={16} />
          {t("actions.share")}
        </button>
      )}
      <button type="button" className="dw-btn" disabled={empty || props.busy} title={props.recording ? t("export.tip") : t("bottom.saveTip")} onClick={props.onSave}>
        <AppIcon name="save" size={16} />
        {props.recording ? t("export.button") : none ? t("bottom.save") : t("bottom.saveN", { count: props.selectedCount })}
      </button>
      <button type="button" className="dw-btn dw-btn--primary" disabled={empty || props.busy} title={t("bottom.copyTip")} onClick={props.onCopy}>
        <AppIcon name="copy" size={16} />
        {label}
      </button>
    </footer>
  );
}
