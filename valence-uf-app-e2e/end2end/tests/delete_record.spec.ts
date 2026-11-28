import { test, expect, seedAuth, waitForHydrated } from "./fixtures";

test.use({ timezoneId: "UTC" });

test.describe("pw-valence-delete-record", () => {
  test("pw-delete-record-hidden-without-admin", async ({ page }) => {
    const seeded = await seedAuth(page, "outsider");
    await page.goto(
      `/valence/schema/${seeded.fixtures.schema_name}/id/${encodeURIComponent(seeded.fixtures.deletable_entity_id)}`,
      { waitUntil: "domcontentloaded" },
    );
    await waitForHydrated(page);
    const card = page.getByTestId("valence-entity-quick-actions-card");
    await expect(card).toContainText("Deleting a record needs ValenceAdmin.", { timeout: 60_000 });
    await expect(page.getByTestId("valence-entity-delete-button")).toHaveCount(0);
  });

  test("pw-delete-record-queues-a-run", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    const { schema_name, deletable_entity_id } = seeded.fixtures;
    await page.goto(`/valence/schema/${schema_name}/id/${encodeURIComponent(deletable_entity_id)}`, {
      waitUntil: "domcontentloaded",
    });
    await waitForHydrated(page);
    const open = page.getByTestId("valence-entity-delete-button").getByRole("button", {
      name: "Delete this record…",
    });
    await expect(open).toBeVisible({ timeout: 60_000 });
    await open.click();

    const dialog = page.getByTestId("valence-queue-deletion-dialog");
    await expect(dialog).toContainText("and the records that depend on it");
    const preview = page.getByTestId("valence-queue-deletion-preview");
    await expect(preview).toContainText("What happens", { timeout: 30_000 });
    await expect(preview).toContainText("It must finish within 30 days, by");
    await expect(preview.locator("time[datetime]")).toBeVisible();

    // The reason is required.
    await page.getByTestId("valence-queue-deletion-confirm").getByRole("button").click();
    await expect(dialog).toContainText("Say why it's being deleted.");
    await page.getByTestId("valence-queue-deletion-reason").locator("textarea").fill("Asked to be removed in e2e");
    await page.getByTestId("valence-queue-deletion-ticket").locator("input").fill("E2E-202");
    await page.getByTestId("valence-queue-deletion-confirm").getByRole("button").click();

    const queued = page.getByTestId("valence-entity-deletion-queued");
    await expect(queued).toContainText("Deletion queued", { timeout: 30_000 });
    await queued.getByRole("button", { name: "Open run" }).click();

    await expect(page.getByTestId("valence-deletion-run-page")).toBeVisible({ timeout: 60_000 });
    const facts = page.getByTestId("valence-deletion-run-facts");
    await expect(facts).toContainText("Asked to be removed in e2e (ticket E2E-202)", {
      timeout: 60_000,
    });
    await expect(page.locator("#valence-deletion-run-header")).toContainText("Waiting to start");
  });
});
