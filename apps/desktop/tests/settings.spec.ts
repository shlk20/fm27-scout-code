import { expect, test } from "playwright/test";

test("settings reports and cleans the local cache", async ({ page }) => {
  await page.addInitScript(() => {
    window.localStorage.setItem("fm27scout.language.v1", "en");
  });
  await page.goto("/");
  await page.getByRole("button", { name: "Open last save" }).click();
  await page.getByRole("button", { name: "Settings" }).click();

  const dialog = page.getByRole("dialog");
  await expect(dialog.getByText("Cache database · 24.0 MB")).toBeVisible();
  await expect(
    dialog.getByText("1 cached saves · 0 stale · 0 orphaned rows"),
  ).toBeVisible();

  await dialog.getByRole("button", { name: "Clean up" }).click();
  await expect(page.getByText("Cache already clean")).toBeVisible();
});

test("color scheme is independent from light and dark mode", async ({ page }) => {
  await page.addInitScript(() => {
    window.localStorage.setItem("fm27scout.language.v1", "en");
  });
  await page.goto("/");
  await page.getByRole("button", { name: "Open last save" }).click();
  await page.getByRole("button", { name: "Settings" }).click();

  const dialog = page.getByRole("dialog");
  const html = page.locator("html");
  const canvas = () =>
    page
      .locator("body")
      .evaluate((element) => getComputedStyle(element).backgroundColor);

  await dialog.getByRole("button", { name: /^Classic/ }).click();
  await expect(html).toHaveAttribute("data-palette", "classic");
  await expect.poll(canvas).toBe("rgb(246, 248, 250)");

  await dialog.getByRole("button", { name: "Dark", exact: true }).click();
  await expect(html).toHaveClass(/dark/);
  await expect(html).toHaveAttribute("data-palette", "classic");
  await expect.poll(canvas).toBe("rgb(1, 4, 9)");

  // The palette choice persists; the appearance choice stays per session.
  await page.reload();
  await expect(html).toHaveAttribute("data-palette", "classic");
  await expect.poll(canvas).toBe("rgb(246, 248, 250)");
});

test("classic palette drops Wise brand colours", async ({ page }) => {
  await page.addInitScript(() => {
    window.localStorage.setItem("fm27scout.language.v1", "en");
    window.localStorage.setItem("fm27scout.palette.v1", "classic");
  });
  await page.goto("/");

  // The dark onboarding tile follows the Classic inverse surface, not Wise olive.
  await expect(page.locator(".card-dark")).toHaveCSS(
    "background-color",
    "rgb(36, 41, 47)",
  );

  await page.getByRole("button", { name: "Open last save" }).click();
  await page.getByRole("button", { name: "Settings" }).click();

  // Dialog scrims are neutral black in Classic instead of Wise olive.
  await expect(page.locator('button[aria-label="Close"]').first()).toHaveCSS(
    "background-color",
    "rgba(0, 0, 0, 0.35)",
  );
});
