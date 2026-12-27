import { test, expect, seedAuth, waitForHydrated } from "./fixtures";

test.use({ timezoneId: "UTC" });

test.describe("pw-valence-traits", () => {
  test("pw-trait-list-happy", async ({ page }) => {
    await seedAuth(page, "admin");
    await page.goto("/valence/traits", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("trait-index-page")).toBeVisible({
      timeout: 60_000,
    });
  });

  test("pw-trait-detail-happy", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    await page.goto(`/valence/traits/${encodeURIComponent(seeded.fixtures.trait_name)}`, {
      waitUntil: "domcontentloaded",
    });
    await waitForHydrated(page);
    await expect(page.getByTestId("valence-trait-detail-page")).toBeVisible({
      timeout: 60_000,
    });
  });

  test("pw-trait-detail-sad-unknown", async ({ page }) => {
    await seedAuth(page, "admin");
    await page.goto("/valence/traits/__valence_e2e_no_such_trait__", {
      waitUntil: "domcontentloaded",
    });
    await waitForHydrated(page);
    await expect(page.getByTestId("valence-trait-detail-page")).toBeVisible({
      timeout: 60_000,
    });
  });

  test("pw-trait-detail-lists-policies", async ({ page }) => {
    await seedAuth(page, "admin");
    await page.goto("/valence/schema/e2e_card_tag", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    const traits = page.getByTestId("valence-schema-traits-card");
    await traits.getByRole("link").first().click();
    await expect(page.getByTestId("valence-trait-detail-page")).toBeVisible({ timeout: 60_000 });
    await expect(page.getByTestId("valence-trait-top-bar")).toContainText("Traits");
    const card = page.getByTestId("valence-trait-policies-card");
    await expect(card).toContainText("Policies it adds", { timeout: 60_000 });
    await expect(card).toContainText("What it allows");
    const rows = card.getByTestId("valence-trait-policy-row");
    await expect(rows).toHaveCount(3);
    await expect(rows.filter({ hasText: "Read" })).toContainText(
      "The owner can read records that carry this trait.",
    );
    await expect(rows.filter({ hasText: "Update" })).toContainText("The owner can change them.");
    await expect(rows.filter({ hasText: "Delete" })).toContainText("owner_by_user_field");
  });
});
