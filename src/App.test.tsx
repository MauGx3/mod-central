import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";
import App from "./App";

afterEach(cleanup);

test("shows the app name", () => {
  render(<App />);
  expect(screen.getByRole("heading", { name: "Mod Central" })).toBeTruthy();
});
