import type { Page } from "@playwright/test";
import {
  test,
  expect,
  seedAuth,
  seedStorage,
  waitForHydrated,
  expandShellNav,
} from "./fixtures";

async function openStorage(page: Page) {
  await page.goto("/valence/storage", { waitUntil: "domcontentloaded" });
  await waitForHydrated(page);
  await expect(page.getByTestId("valence-storage-page")).toBeVisible({
    timeout: 60_000,
  });
}

test.describe("pw-valence-storage", () => {
  test("pw-storage-measured-shows-latest-run-only", async ({ page }) => {
    await seedAuth(page, "admin");
    await seedStorage(page, "measured");
    await openStorage(page);
    // 812,400 + 241,900 + 58,300 rows in the newer run; the older one had 900,000.
    await expect(page.getByTestId("storage-stat-rows")).toContainText("1,112,600");
    const table = page.getByTestId("storage-schema-table");
    await expect(table).toContainText("tag");
    await expect(table).toContainText("Measured");
    await expect(page.getByTestId("storage-history-chart")).toBeVisible();
    await expect(page.getByTestId("storage-banner-not-measured")).toHaveCount(0);
    await expect(page.getByTestId("storage-error")).toHaveCount(0);
  });

  test("pw-storage-empty-tables-not-measured", async ({ page }) => {
    await seedAuth(page, "admin");
    await seedStorage(page, "empty");
    await openStorage(page);
    await expect(page.getByTestId("storage-banner-not-measured")).toBeVisible();
    await expect(page.getByTestId("storage-stat-size")).toContainText("Not measured");
    await expect(page.getByTestId("storage-stat-cost")).toContainText("Needs a size");
    await expect(page.getByTestId("storage-run-status")).toContainText("Not scheduled");
    await expect(page.getByTestId("storage-run-now")).toHaveCount(0);
    await expect(page.getByTestId("storage-history-empty")).toBeVisible();
    await expect(page.getByTestId("storage-error")).toHaveCount(0);
  });

  test("pw-storage-stale-partition", async ({ page }) => {
    await seedAuth(page, "admin");
    await seedStorage(page, "stale", { chronon: true });
    await openStorage(page);
    const banner = page.getByTestId("storage-banner-stale");
    await expect(banner).toContainText("These sizes are 3 days old");
    await expect(banner.getByText("Open the run in Chronon")).toBeVisible();
    await expect(page.getByTestId("storage-run-status")).toContainText("3 days old");
  });

  test("pw-storage-estimated-backend", async ({ page }) => {
    await seedAuth(page, "admin");
    await seedStorage(page, "estimated");
    await openStorage(page);
    await expect(page.getByTestId("storage-banner-estimated")).toBeVisible();
    await expect(page.getByTestId("storage-stat-size")).toContainText("About");
    await expect(page.getByTestId("storage-schema-table")).toContainText("Estimated");
  });

  test("pw-storage-failed-schemas", async ({ page }) => {
    await seedAuth(page, "admin");
    await seedStorage(page, "failed");
    await openStorage(page);
    const banner = page.getByTestId("storage-banner-failed");
    await expect(banner).toContainText("2 schemas weren't measured");
    await expect(banner).toContainText("account_membership and user_counter");
    await expect(page.getByTestId("storage-schema-table")).toContainText(
      "Couldn't measure",
    );
  });

  test("pw-storage-no-settings-size-only", async ({ page }) => {
    await seedAuth(page, "admin");
    await seedStorage(page, "no_copies_no_price");
    await openStorage(page);
    await expect(page.getByTestId("storage-banner-copies")).toContainText(
      "Cost may be higher",
    );
    await expect(page.getByTestId("storage-banner-size-only")).toContainText("Size only");
    await expect(page.getByTestId("storage-stat-cost")).toContainText("Set a price");
    await expect(page.getByTestId("storage-stat-copies")).toContainText(
      "Stored with 1 copy",
    );
  });

  test("pw-storage-settings-save", async ({ page }) => {
    await seedAuth(page, "admin");
    await seedStorage(page, "no_copies_no_price");
    await openStorage(page);
    await page.getByTestId("storage-banner-size-only").getByRole("button", { name: "Set a price" }).click();
    const form = page.getByTestId("storage-settings-form");
    await expect(form).toBeVisible();
    await expect(form).toContainText("it can't see any");
    await form.getByText("Set it myself").click();
    await page.getByTestId("storage-settings-copies").locator("input").fill("2");
    await page.getByTestId("storage-settings-price").locator("input").fill("0.115");
    await expect(page.getByTestId("storage-settings-preview")).toContainText(
      "× 2 copies × $0.115",
    );
    await page.getByTestId("storage-settings-save").getByRole("button").click();
    await expect(form).toHaveCount(0);
    await expect(page.getByTestId("storage-stat-cost")).toContainText("$");
    await expect(page.getByTestId("storage-stat-copies")).toContainText(
      "Stored with 2 copies",
    );
    await expect(page.getByTestId("storage-worked-out")).toContainText("2 copies × $0.115");
    await expect(page.getByTestId("storage-banner-size-only")).toHaveCount(0);
    await expect(page.getByTestId("storage-banner-copies")).toHaveCount(0);
  });

  test("pw-storage-settings-rejects-bad-copies", async ({ page }) => {
    await seedAuth(page, "admin");
    await seedStorage(page, "measured");
    await openStorage(page);
    // Opening and closing the dialog must not remount the page.
    await page.getByTestId("storage-stats").evaluate((el) => {
      (el as HTMLElement & { __pwMarker?: string }).__pwMarker = "kept";
    });
    await page.getByTestId("storage-change-settings").getByRole("button").click();
    const form = page.getByTestId("storage-settings-form");
    await form.getByText("Set it myself").click();
    await page.getByTestId("storage-settings-copies").locator("input").fill("40");
    await page.getByTestId("storage-settings-save").getByRole("button").click();
    await expect(page.getByTestId("storage-settings-error")).toContainText(
      "Copies kept must be a whole number from 1 to 10",
    );
    await expect(form).toBeVisible();
    await page.getByTestId("storage-settings-cancel").getByRole("button").click();
    await expect(form).toHaveCount(0);
    const marker = await page
      .getByTestId("storage-stats")
      .evaluate((el) => (el as HTMLElement & { __pwMarker?: string }).__pwMarker);
    expect(marker).toBe("kept");
  });

  test("pw-storage-run-now-with-chronon", async ({ page }) => {
    await seedAuth(page, "admin");
    await seedStorage(page, "measured", { chronon: true });
    await openStorage(page);
    await expect(page.getByTestId("storage-run-status")).toContainText("Healthy");
    await expect(page.getByTestId("storage-open-chronon")).toBeVisible();
    await page.getByTestId("storage-run-now").getByRole("button").click();
    await expect(page.getByTestId("storage-run-started")).toContainText("e2e-storage-run");
  });

  test("pw-storage-non-admin-denied", async ({ page }) => {
    await seedAuth(page, "outsider");
    await seedStorage(page, "measured");
    await openStorage(page);
    await expect(page.getByTestId("storage-denied")).toContainText(
      "Storage is for site owners",
    );
    await expect(page.getByTestId("storage-stats")).toHaveCount(0);
    await expandShellNav(page);
    await expect(page.getByTestId("nav-dashboard")).toBeVisible({ timeout: 30_000 });
    await expect(page.getByTestId("nav-storage")).toHaveCount(0);
    await page.getByTestId("storage-denied-open-your-data").getByRole("button").click();
    await expect(page.getByTestId("valence-my-data-page")).toBeVisible({
      timeout: 60_000,
    });
  });

  test("pw-storage-admin-nav-item", async ({ page }) => {
    await seedAuth(page, "admin");
    await seedStorage(page, "measured");
    await page.goto("/valence", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expandShellNav(page);
    await page.getByTestId("nav-storage").click();
    await expect(page.getByTestId("valence-storage-page")).toBeVisible({
      timeout: 60_000,
    });
  });

  test("pw-storage-phone-width", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await seedAuth(page, "admin");
    await seedStorage(page, "measured");
    await openStorage(page);
    await expect(page.getByTestId("storage-stat-size")).toBeVisible();
    await expect(page.getByTestId("storage-schema-table")).toBeVisible();
    await expect(page.getByTestId("storage-how-card")).toBeVisible();
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - window.innerWidth,
    );
    expect(overflow).toBeLessThanOrEqual(1);
  });
});
