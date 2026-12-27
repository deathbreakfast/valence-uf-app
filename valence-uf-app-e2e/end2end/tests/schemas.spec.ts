import { test, expect, seedAuth, waitForHydrated } from "./fixtures";

test.use({ timezoneId: "UTC" });

test.describe("pw-valence-schemas", () => {
  test("pw-schema-list-happy", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    await page.goto("/valence/schema", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("schema-index-page")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByText(seeded.fixtures.schema_name).first()).toBeVisible({
      timeout: 60_000,
    });
  });

  test("pw-schema-detail-happy", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    await page.goto(`/valence/schema/${encodeURIComponent(seeded.fixtures.schema_name)}`, {
      waitUntil: "domcontentloaded",
    });
    await waitForHydrated(page);
    await expect(page.getByTestId("valence-schema-detail-page")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByText(seeded.fixtures.schema_name).first()).toBeVisible();
  });

  test("pw-schema-detail-sad-unknown", async ({ page }) => {
    await seedAuth(page, "admin");
    await page.goto("/valence/schema/__valence_e2e_no_such_schema__", {
      waitUntil: "domcontentloaded",
    });
    await waitForHydrated(page);
    await expect(page.getByTestId("valence-schema-detail-page")).toBeVisible({
      timeout: 60_000,
    });
    // Detail page shows empty/error state rather than crashing.
    await expect(page.getByTestId("valence-app-root")).toBeVisible();
  });

  test("pw-schema-page-crumbs-flags-and-newest", async ({ page }) => {
    await seedAuth(page, "admin");
    await page.goto("/valence/schema/e2e_card", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("valence-schema-top-bar")).toContainText("Schemas", {
      timeout: 60_000,
    });
    await expect(page.getByTestId("valence-schema-who-can-see")).toContainText(
      "Everyone signed in can open schema pages.",
    );
    const fields = page.getByTestId("valence-schema-fields-table-card");
    const user = fields.getByTestId("valence-schema-field-row").filter({ hasText: "user" }).first();
    await expect(user.getByTestId("valence-schema-field-flags")).toContainText("Indexed");
    const id = fields.getByTestId("valence-schema-field-row").filter({ hasText: /^id/ }).first();
    await expect(id.getByTestId("valence-schema-field-flags")).toContainText("Primary key");
    await expect(fields).not.toContainText("searchable");

    const newest = page.getByTestId("valence-schema-samples-card");
    await expect(newest).toContainText("Newest records");
    await expect(newest.getByTestId("valence-samples-caption")).toContainText(
      "Ids only. Opening one shows only what its read policy lets you read.",
    );
    await expect(newest.getByRole("link", { name: "e2e-card-1" })).toBeVisible({ timeout: 60_000 });
  });

  test("pw-schema-data-uses-list-console-reads", async ({ page }) => {
    await seedAuth(page, "admin");
    await page.goto("/valence/schema/e2e_card", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    const panel = page.getByTestId("valence-schema-data-uses");
    const row = panel
      .getByTestId("valence-data-use-row")
      .filter({ hasText: "Show a record on its detail page" })
      .first();
    await expect(row).toBeVisible({ timeout: 60_000 });
    await expect(row.getByTestId("valence-data-use-console")).toContainText("Valence console");
  });
});
