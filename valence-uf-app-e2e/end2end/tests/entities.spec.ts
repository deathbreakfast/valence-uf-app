import { test, expect, seedAuth, waitForHydrated } from "./fixtures";
import type { Page } from "@playwright/test";

test.use({ timezoneId: "UTC" });

/** `valence-uf-app-e2e/src/records_fixtures.rs`. */
const NOTE = {
  table: "e2e_note",
  adminNote: "nt_01JQ8Z5Y6M8K3T2V1W0X9Y8Z7A",
  outsiderNote: "nt_01JQ8Z5Y6M8K3T2V1W0X9Y8Z7B",
  adminName: "Avery Admin",
  tags: ["tg_events", "tg_q2"],
  policy: "owner_by_user_field",
} as const;

async function openRecord(page: Page, schema: string, id: string) {
  await page.goto(`/valence/schema/${encodeURIComponent(schema)}/id/${encodeURIComponent(id)}`, {
    waitUntil: "domcontentloaded",
  });
  await waitForHydrated(page);
  await expect(page.getByTestId("valence-entity-page")).toBeVisible({ timeout: 60_000 });
}

test.describe("pw-valence-entities", () => {
  test("pw-entity-view-happy", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    await openRecord(page, seeded.fixtures.schema_name, seeded.fixtures.entity_id);
    await expect(page.getByTestId("valence-entity-fields-card")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByTestId("valence-entity-shown-under")).toContainText(
      "Show a record on its detail page",
    );
    const crumbs = page.getByTestId("valence-entity-breadcrumb");
    await expect(crumbs.getByRole("link", { name: "Schemas" })).toBeVisible();
    await expect(crumbs.getByRole("link", { name: seeded.fixtures.schema_name })).toBeVisible();
  });

  test("pw-entity-missing-shows-missing-state", async ({ page }) => {
    await seedAuth(page, "admin");
    await openRecord(page, NOTE.table, "nt_missing");
    const missing = page.getByTestId("valence-entity-missing");
    await expect(missing).toBeVisible({ timeout: 60_000 });
    await expect(missing).toContainText(`Nothing in ${NOTE.table} has the id nt_missing`);
    await expect(missing.getByRole("button", { name: "Search Deletions" })).toBeVisible();
    await expect(missing.getByRole("button", { name: `Back to ${NOTE.table}` })).toBeVisible();
  });

  test("pw-entity-hidden-names-policy", async ({ page }) => {
    await seedAuth(page, "outsider");
    await openRecord(page, NOTE.table, NOTE.adminNote);
    const hidden = page.getByTestId("valence-entity-hidden");
    await expect(hidden).toBeVisible({ timeout: 60_000 });
    await expect(hidden).toContainText("You can't read this record");
    await expect(page.getByTestId("valence-entity-hidden-reason")).toContainText(NOTE.policy);
    await expect(page.getByTestId("valence-entity-hidden-owner")).toContainText(NOTE.adminName);
    await expect(page.getByTestId("valence-entity-fields-card")).toHaveCount(0);
    await expect(
      page.getByTestId("valence-entity-visible-facts").locator("time[datetime]"),
    ).toBeVisible();
  });

  test("pw-entity-hidden-admin-sees-quick-actions", async ({ page }) => {
    await seedAuth(page, "admin");
    await openRecord(page, NOTE.table, NOTE.outsiderNote);
    await expect(page.getByTestId("valence-entity-hidden")).toBeVisible({ timeout: 60_000 });
    await expect(page.getByTestId("valence-entity-quick-actions-card")).toBeVisible();
  });

  test("pw-entity-hidden-fields-name-policy", async ({ page }) => {
    const seeded = await seedAuth(page, "outsider");
    await openRecord(page, seeded.fixtures.schema_name, seeded.fixtures.entity_id);
    const hiddenField = page.getByTestId("valence-entity-field-hidden").first();
    await expect(hiddenField).toBeVisible({ timeout: 60_000 });
    await expect(hiddenField).toContainText("Hidden");
    await expect(hiddenField).toContainText("(owner_by_id)");
  });

  test("pw-entity-owner-card-names-owner", async ({ page }) => {
    await seedAuth(page, "admin");
    await openRecord(page, NOTE.table, NOTE.adminNote);
    const owner = page.getByTestId("valence-entity-owner-card");
    await expect(owner).toContainText(NOTE.adminName, { timeout: 60_000 });
    await expect(owner).toContainText("@admin");
    await expect(owner.getByTestId("valence-owner-you")).toBeVisible();
    await expect(page.getByTestId("valence-entity-title")).toContainText(
      "Book the venue for the June meetup",
    );
  });

  test("pw-entity-tags-are-separate-links", async ({ page }) => {
    await seedAuth(page, "admin");
    await openRecord(page, NOTE.table, NOTE.adminNote);
    const card = page.getByTestId("valence-entity-connections-card");
    for (const tag of NOTE.tags) {
      const link = card.getByRole("link", { name: tag, exact: true });
      await expect(link).toBeVisible({ timeout: 60_000 });
      await expect(link).toHaveAttribute("href", new RegExp(`/valence/schema/tag/id/${tag}$`));
    }
  });

  test("pw-entity-datetime-is-a-timestamp", async ({ page }) => {
    await seedAuth(page, "admin");
    await openRecord(page, NOTE.table, NOTE.adminNote);
    const time = page.getByTestId("valence-entity-fields-card").locator("time[datetime]").first();
    await expect(time).toBeVisible({ timeout: 60_000 });
    await time.hover();
    await expect(page.getByTestId("timestamp-card-utc").first()).toContainText("UTC");
  });

  test("pw-entity-phone-width", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await seedAuth(page, "admin");
    await openRecord(page, NOTE.table, NOTE.adminNote);
    await expect(page.getByTestId("valence-entity-fields-card")).toBeVisible({
      timeout: 60_000,
    });
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow).toBeLessThanOrEqual(1);
  });

  test("pw-entity-privacy-outsider-loads-sad", async ({ page }) => {
    const seeded = await seedAuth(page, "outsider");
    await openRecord(page, seeded.fixtures.schema_name, seeded.fixtures.entity_id);
  });
});
