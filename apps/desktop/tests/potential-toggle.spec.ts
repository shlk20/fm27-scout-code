import { expect, test } from "playwright/test";

test("attribute panel switches between current and PA-projected values", async ({ page }) => {
  await page.addInitScript(() => {
    window.localStorage.setItem("fm27scout.language.v1", "en");
  });
  await page.goto("/");
  await page.getByRole("button", { name: "Open last save" }).click();

  await page.getByPlaceholder("Search players, clubs…").fill("Modrić");
  const row = page.locator("tbody tr", { hasText: "Luka Modrić" }).first();
  await expect(row).toBeVisible();
  await row.click();

  const inspector = page.locator("aside").last();
  const current = inspector.getByRole("button", { name: "Current", exact: true });
  const atPa = inspector.getByRole("button", { name: "At PA", exact: true });
  await expect(current).toHaveAttribute("aria-pressed", "true");
  await expect(atPa).toHaveAttribute("aria-pressed", "false");

  const value = inspector.getByTestId("attribute-finishing-value");
  const delta = inspector.getByTestId("attribute-finishing-delta");
  await expect(value).toHaveText("10");
  await expect(delta).toHaveCount(0);

  await atPa.click();
  await expect(atPa).toHaveAttribute("aria-pressed", "true");
  await expect(current).toHaveAttribute("aria-pressed", "false");
  await expect(value).toHaveText("12");
  await expect(delta).toHaveText("+2");
  await expect(inspector.getByText("Equilibrium estimate if CA reaches PA.")).toBeVisible();
  await expect(inspector.getByText("Target PA 180", { exact: false })).toBeVisible();
  await expect(inspector.getByText("At age 40", { exact: false })).toBeVisible();

  // Raw mode shows the internal 1–100 values and the common shift.
  await inspector.getByRole("switch", { name: "Raw values" }).click();
  await expect(value).toHaveText("60");
  await expect(delta).toHaveText("+12");

  await current.click();
  await expect(current).toHaveAttribute("aria-pressed", "true");
  await expect(value).toHaveText("48");
  await expect(delta).toHaveCount(0);
});
