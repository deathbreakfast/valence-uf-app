import { test, expect, seedAuth, waitForHydrated } from "./fixtures";

test.use({ timezoneId: "UTC" });

/** `valence-uf-app-e2e/src/records_fixtures.rs`. */
const NOTE_TABLE = "e2e_note";
const NOTE_ID = "nt_01JQ8Z5Y6M8K3T2V1W0X9Y8Z7A";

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

  test("pw-schema-detail-flags-and-newest-records", async ({ page }) => {
    await seedAuth(page, "admin");
    await page.goto(`/valence/schema/${NOTE_TABLE}`, { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("valence-schema-detail-page")).toBeVisible({
      timeout: 60_000,
    });
    await expect(
      page.getByTestId("valence-schema-breadcrumb").getByRole("link", { name: "Schemas" }),
    ).toBeVisible();
    await expect(page.getByTestId("valence-schema-who-can-see")).toContainText(
      "Everyone signed in can open schema pages.",
    );

    const fields = page.getByTestId("valence-schema-fields-table-card");
    const title = fields.getByTestId("valence-schema-field-row").filter({ hasText: "title" });
    await expect(title.getByTestId("valence-schema-field-flag")).toHaveText(["Indexed"]);
    const user = fields.getByTestId("valence-schema-field-row").filter({ hasText: /^user/ });
    await expect(user).toContainText("from OwnedByUser");
    await expect(fields).not.toContainText("searchable");

    const samples = page.getByTestId("valence-schema-samples-card");
    await expect(samples).toContainText("Newest records");
    await expect(page.getByTestId("valence-samples-caption")).toHaveText(
      "Ids only. Opening one shows only what its read policy lets you read.",
    );
    const row = samples.getByTestId("valence-samples-row").filter({ hasText: NOTE_ID });
    await expect(row).toBeVisible({ timeout: 60_000 });
    await expect(row.locator("time[datetime]")).toBeVisible();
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
});
