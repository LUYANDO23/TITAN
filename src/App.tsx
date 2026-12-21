import FormatToolbar from "./components/editor/FormatToolbar";
import ScreenplayEditor from "./components/editor/ScreenplayEditor";
import { useFileShortcuts } from "./hooks/useShortcuts";

export default function App() {
  useFileShortcuts();

  return (
    <div className="app">
      <FormatToolbar />
      <div className="workspace">
        <ScreenplayEditor />
      </div>
    </div>
  );
}