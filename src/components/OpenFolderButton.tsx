import { useT } from "../i18n";
import { AppIcon } from "./AppIcons";

/** The folder button of the bottom bar: opens the save folder of the mode on show. */
export function OpenFolderButton(props: { onClick: () => void }) {
  const { t } = useT();
  return (
    <button type="button" className="dw-iconbtn bottombar__folder" aria-label={t("save.openFolder")} title={t("save.openFolder")} onClick={props.onClick}>
      <AppIcon name="folder" size={18} />
    </button>
  );
}
