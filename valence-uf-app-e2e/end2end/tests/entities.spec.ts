import { test, expect, seedAuth, waitForHydrated } from "./fixtures";
import type { Page } from "@playwright/test";

test.use({ timezoneId: "UTC" });

const CARD = "/valence/schema/e2e_card/id/e2e-card-1";

async function openRecord(page: Page, path: string) {
  await page.goto(path, { waitUntil: "domcontentloaded" });
  await waitForHydrated(page);
  await expect(page.getByTestId("valence-entity-page")).toBeVisible({ timeout: 60_000 });
}

test.describe("pw-valence-entities", () => {
  test("pw-entity-view-happy", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    const path = `/valence/schema/${encodeURIComponent(seeded.fixtures.schema_name)}/id/${encodeURIComponent(seeded.fixtures.entity_id)}`;
    await page.goto(path, { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("valence-entity-page")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByTestId("valence-entity-fields-card")).toBeVisible({
      timeout: 60_000,
    });
  });

  test("pw-entity-view-sad-unknown", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    const path = `/valence/schema/${encodeURIComponent(seeded.fixtures.schema_name)}/id/__valence_e2e_missing_entity__`;
    await page.goto(path, { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("valence-entity-page")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByTestId("valence-app-root")).toBeVisible();
  });

  test("pw-entity-privacy-outsider-loads-sad", async ({ page }) => {
    const seeded = await seedAuth(page, "outsider");
    const path = `/valence/schema/${encodeURIComponent(seeded.fixtures.schema_name)}/id/${encodeURIComponent(seeded.fixtures.entity_id)}`;
    await page.goto(path, { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    // Outsider may see redacted fields but must not crash the page.
    await expect(page.getByTestId("valence-entity-page")).toBeVisible({
      timeout: 60_000,
    });
  });

  test("pw-entity-hidden-names-policy", async ({ page }) => {
    await seedAuth(page, "outsider");
    await openRecord(page, "/valence/schema/e2e_note/id/e2e-my-note-1");
    const hidden = page.getByTestId("valence-entity-hidden");
    await expect(hidden).toContainText("You can't read this record", { timeout: 60_000 });
    await expect(hidden).toContainText("owner_by_user_field");
    await expect(hidden).toContainText("lets only its owner read it");
    const facts = page.getByTestId("valence-entity-hidden-facts");
    await expect(facts).toContainText("What you can see");
    await expect(facts).toContainText("Avery Admin");
    await expect(page.getByTestId("valence-entity-fields-card")).toHaveCount(0);
    await expect(page.getByTestId("valence-entity-top-bar")).toContainText("Schemas");
  });

  test("pw-entity-hidden-admin-sees-quick-actions", async ({ page }) => {
    await seedAuth(page, "admin");
    await openRecord(page, "/valence/schema/e2e_note/id/e2e-stranger-note");
    await expect(page.getByTestId("valence-entity-hidden")).toContainText(
      "You can't read this record",
      { timeout: 60_000 },
    );
    await expect(
      page.getByTestId("valence-entity-delete-button").getByRole("button", {
        name: "Delete this record…",
      }),
    ).toBeVisible();
    await expect(page.getByTestId("valence-entity-hidden-back")).toContainText("Back to e2e_note");
  });

  test("pw-entity-missing-state", async ({ page }) => {
    await seedAuth(page, "admin");
    await openRecord(page, "/valence/schema/e2e_note/id/e2e-no-such-note");
    const missing = page.getByTestId("valence-entity-missing");
    await expect(missing).toContainText("No e2e_note with this id", { timeout: 60_000 });
    await expect(missing).toContainText("Nothing in e2e_note has the id e2e-no-such-note");
    await expect(page.getByRole("button", { name: "Search Deletions" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Back to e2e_note" })).toBeVisible();
  });

  test("pw-entity-hidden-field-names-policy", async ({ page }) => {
    await seedAuth(page, "outsider");
    await openRecord(page, CARD);
    const fields = page.getByTestId("valence-entity-fields-card");
    const note = fields.getByTestId("valence-entity-field-row").filter({ hasText: "private_note" });
    await expect(note).toContainText("Hidden", { timeout: 60_000 });
    await expect(note).toContainText("Only the owner can read it (owner_by_user_field).");
    await expect(note).not.toContainText("Ask about parking");
    const status = fields.getByTestId("valence-entity-field-row").filter({ hasText: "status" });
    await expect(status).toContainText("One of: open, in progress, done");
    await expect(status).toContainText("In progress");
    const due = fields.getByTestId("valence-entity-field-row").filter({ hasText: "due_on" });
    await expect(due.locator("time[datetime]")).toBeVisible();
    await expect(fields).not.toContainText("2026-06-04T17:00:00Z");
  });

  test("pw-entity-owner-card-names-owner", async ({ page }) => {
    await seedAuth(page, "admin");
    await openRecord(page, CARD);
    await expect(page.getByTestId("valence-entity-header")).toContainText(
      "Book the venue for the June meetup",
      { timeout: 60_000 },
    );
    await expect(page.getByTestId("valence-entity-header")).toContainText("e2e_card · e2e-card-1");
    await expect(page.getByTestId("valence-entity-shown-under")).toContainText(
      "Show a record on its detail page",
    );
    const owner = page.getByTestId("valence-entity-owner-card");
    await expect(owner).toContainText("Avery Admin");
    await expect(owner).toContainText("@admin · Active member");
    await expect(owner.getByTestId("valence-owner-you")).toContainText("You");
    const crumbs = page.getByTestId("valence-entity-top-bar");
    await expect(crumbs).toContainText("e2e_card");
    await expect(crumbs).toContainText("Book the venue for the June meetup");
  });

  test("pw-entity-tags-are-separate-links", async ({ page }) => {
    await seedAuth(page, "admin");
    await openRecord(page, CARD);
    const row = page
      .getByTestId("valence-entity-connections-card")
      .getByTestId("valence-entity-connection-row")
      .filter({ hasText: "tags" });
    const links = row.getByTestId("valence-entity-connection-link");
    await expect(links).toHaveCount(2, { timeout: 60_000 });
    await expect(links.nth(0)).toContainText(/e2e-tag-(ops|venue)/);
    await expect(row.getByRole("link", { name: "e2e-tag-ops" })).toHaveAttribute(
      "href",
      /\/valence\/schema\/e2e_card_tag\/id\/e2e-tag-ops/,
    );
    await expect(row).not.toContainText("e2e-tag-ops, e2e-tag-venue");
  });

  test("pw-entity-phone-width", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await seedAuth(page, "admin");
    await openRecord(page, CARD);
    for (const id of [
      "valence-entity-header",
      "valence-entity-fields-card",
      "valence-entity-owner-card",
    ]) {
      const box = await page.getByTestId(id).boundingBox();
      expect(box, id).not.toBeNull();
      expect(box!.x + box!.width, id).toBeLessThanOrEqual(391);
    }
  });
});
