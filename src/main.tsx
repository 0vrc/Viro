import React from "react";
import ReactDOM from "react-dom/client";
import App from "./app/App";
import { startAppearance } from "./lib/appearance";
import "./styles/fonts.css";
import "./styles/tokens.css";

startAppearance();
ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
