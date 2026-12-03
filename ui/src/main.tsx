import "@fontsource-variable/inter";
import "@fontsource-variable/jetbrains-mono";
import "./index.css";
import { createRoot } from "react-dom/client";
import App from "./App";

// StrictMode не используем: он дважды запускал бы init() и подписку на прогресс экспорта.
createRoot(document.getElementById("root")!).render(<App />);
