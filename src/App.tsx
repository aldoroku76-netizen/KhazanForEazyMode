import { useEffect, useState } from "react";
import { LauncherView } from "./components/LauncherView";
import { OverlayView } from "./components/OverlayView";
import { useTrainer } from "./hooks/useTrainer";

export function App() {
  const [isOverlayWindow, setIsOverlayWindow] = useState(
    () => window.location.hash === "#overlay"
  );

  useEffect(() => {
    const onHashChange = () => setIsOverlayWindow(window.location.hash === "#overlay");
    window.addEventListener("hashchange", onHashChange);
    return () => window.removeEventListener("hashchange", onHashChange);
  }, []);

  const {
    snapshot,
    errorBanner,
    isSuspended,
    attachGame,
    detachGame,
    launchGame,
    toggleModule,
    disableAllModules,
    updateGamePath,
    setOverlayMode,
  } = useTrainer();

  if (isOverlayWindow) {
    return (
      <OverlayView
        snapshot={snapshot}
        isSuspended={isSuspended}
        onToggleModule={toggleModule}
        onDisableAll={disableAllModules}
        onRestoreLauncher={() => void setOverlayMode(false)}
      />
    );
  }

  return (
    <LauncherView
      snapshot={snapshot}
      errorBanner={errorBanner}
      isSuspended={isSuspended}
      onLaunchGame={() => void launchGame()}
      onAttachGame={() => void attachGame()}
      onDetachGame={() => void detachGame()}
      onToggleModule={(id, en) => void toggleModule(id, en)}
      onDisableAll={() => void disableAllModules()}
      onUpdateGamePath={(p) => void updateGamePath(p)}
      onEnterOverlay={() => void setOverlayMode(true)}
    />
  );
}

export default App;
