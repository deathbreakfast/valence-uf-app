import { test, expect, seedAuth, waitForHydrated } from "./fixtures";

test.use({ timezoneId: "UTC" });

function deletionRunPath(schema: string, runId: string) {
  return `/valence/schema/${encodeURIComponent(schema)}/deletion/${encodeURIComponent(runId)}`;
}

test.describe("pw-valence-deletions", () => {
  test("pw-deletion-index-happy", async ({ page }) => {
    await seedAuth(page, "admin");
    await page.goto("/valence/deletions", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("valence-deletion-index-page")).toBeVisible({
      timeout: 60_000,
    });
  });

  test("pw-deletion-index-columns-and-info", async ({ page }) => {
    await seedAuth(page, "admin");
    await page.goto("/valence/deletions", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("valence-deletions-info")).toContainText(
      "Everyone signed in can see this list.",
    );
    const list = page.locator("#valence-deletions-list");
    for (const column of ["What", "Requested by", "Reason", "Status", "Progress", "Requested", "Due by"]) {
      await expect(list.getByText(column, { exact: true }).first()).toBeVisible({ timeout: 60_000 });
    }
    await expect(list).toContainText("Closed the e2e account", { timeout: 60_000 });
    await expect(list).toContainText("Waiting to start");
    await expect(list.locator("time[datetime]").first()).toBeVisible();
  });

  test("pw-deletion-index-tabs-keep-query", async ({ page }) => {
    await seedAuth(page, "admin");
    await page.goto("/valence/deletions", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    const tabs = page.getByTestId("valence-deletions-tabs");
    await tabs.getByRole("tab", { name: "Failed" }).click();
    await expect(page).toHaveURL(/\?tab=failed/);
    const list = page.locator("#valence-deletions-list");
    await expect(list).toContainText("Club closed its e2e workspace", { timeout: 60_000 });
    await expect(list).not.toContainText("Closed the e2e account");
    // The page stays mounted: the info line is the same element after the switch.
    await expect(page.getByTestId("valence-deletions-info")).toBeVisible();
    await tabs.getByRole("tab", { name: "All" }).click();
    await expect(page).not.toHaveURL(/tab=/);
  });

  test("pw-deletion-index-empty-search", async ({ page }) => {
    await seedAuth(page, "admin");
    await page.goto("/valence/deletions?tab=done", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("valence-deletions-empty")).toContainText("No deletions yet", {
      timeout: 60_000,
    });
  });

  test("pw-deletion-run-detail-happy", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    await page.goto(deletionRunPath(seeded.fixtures.schema_name, seeded.fixtures.deletion_run_id), {
      waitUntil: "domcontentloaded",
    });
    await waitForHydrated(page);
    await expect(page.getByTestId("valence-deletion-run-page")).toBeVisible({
      timeout: 60_000,
    });
  });

  test("pw-deletion-run-detail-sad-unknown", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    await page.goto(
      deletionRunPath(seeded.fixtures.schema_name, "__valence_e2e_missing_deletion__"),
      { waitUntil: "domcontentloaded" },
    );
    await waitForHydrated(page);
    await expect(page.getByTestId("valence-deletion-run-page")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByText("Run not found")).toBeVisible({ timeout: 60_000 });
  });

  test("pw-deletion-run-stepper-summary-outside", async ({ page }) => {
    const seeded = await seedAuth(page, "outsider");
    await page.goto(
      deletionRunPath(seeded.fixtures.schema_name, seeded.fixtures.request_deletion_run_id),
      { waitUntil: "domcontentloaded" },
    );
    await waitForHydrated(page);
    await expect(page.locator("#valence-deletion-run-header")).toContainText("Deleting ", {
      timeout: 60_000,
    });
    await expect(page.locator("#valence-deletion-run-back")).toContainText("Deletions");
    const stepper = page.getByTestId("valence-deletion-run-stepper");
    for (const step of ["Requested", "Removing records in Valence", "Outside Valence", "Done"]) {
      await expect(stepper).toContainText(step);
    }
    const facts = page.getByTestId("valence-deletion-run-facts");
    await expect(facts).toContainText("Closed the e2e account (ticket E2E-101)", { timeout: 60_000 });
    await expect(facts).toContainText("Must finish by");
    await expect(facts).toContainText("30 days after the request");
    await expect(facts.locator("time[datetime]").first()).toBeVisible();
    await expect(page.getByTestId("valence-deletion-run-summary")).toContainText("What gets removed");
    const outside = page.getByTestId("valence-deletion-run-outside");
    for (const row of ["Spectra events", "Search and page caches", "Database backups"]) {
      await expect(outside).toContainText(row);
    }
    await expect(page.locator("#valence-deletion-run-cancel")).toContainText(
      "Cancelling or retrying a deletion needs ValenceAdmin.",
    );
    await expect(page.getByTestId("valence-deletion-cancel-button")).toHaveCount(0);
  });

  test("pw-deletion-run-cancel-with-reason", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    await page.goto(
      deletionRunPath(seeded.fixtures.schema_name, seeded.fixtures.request_deletion_run_id),
      { waitUntil: "domcontentloaded" },
    );
    await waitForHydrated(page);
    const cancel = page.getByTestId("valence-deletion-cancel-button").getByRole("button", {
      name: "Cancel deletion",
    });
    await expect(cancel).toBeVisible({ timeout: 60_000 });
    await cancel.click();
    const dialog = page.getByTestId("valence-deletion-cancel-dialog");
    await expect(dialog).toContainText("stay done");
    await expect(dialog).toContainText("must finish by");
    // A reason is required.
    await page.getByTestId("valence-deletion-cancel-confirm").getByRole("button").click();
    await expect(dialog).toContainText("Say why it's being cancelled.");
    await page.getByTestId("valence-deletion-cancel-reason").locator("textarea").fill("Asked by mistake in e2e");
    await page.getByTestId("valence-deletion-cancel-confirm").getByRole("button").click();
    await expect(page.getByTestId("valence-deletion-cancel-result")).toContainText(
      "Deletion cancelled",
      { timeout: 30_000 },
    );
    await expect(page.locator("#valence-deletion-run-header")).toContainText("Cancelled", {
      timeout: 30_000,
    });
    await expect(page.getByTestId("valence-deletion-run-facts")).toContainText(
      "Asked by mistake in e2e",
      { timeout: 30_000 },
    );
  });

  test("pw-deletion-run-failed-banner-and-retry", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    await page.goto(
      deletionRunPath(seeded.fixtures.schema_name, seeded.fixtures.failed_deletion_run_id),
      { waitUntil: "domcontentloaded" },
    );
    await waitForHydrated(page);
    const failure = page.getByTestId("valence-deletion-run-failure");
    await expect(failure).toContainText("Stopped at the invoice step", { timeout: 60_000 });
    await expect(failure).toContainText("retry the failed steps");
    const retry = page.getByTestId("valence-deletion-retry-button").getByRole("button", {
      name: "Retry failed steps",
    });
    await expect(retry).toBeVisible();
    await retry.click();
    await expect(
      page.getByTestId("valence-deletion-retry-result").or(page.getByTestId("valence-action-error")),
    ).toBeVisible({ timeout: 30_000 });
  });

  test("pw-deletion-run-phone-width", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    const seeded = await seedAuth(page, "admin");
    await page.goto(
      deletionRunPath(seeded.fixtures.schema_name, seeded.fixtures.request_deletion_run_id),
      { waitUntil: "domcontentloaded" },
    );
    await waitForHydrated(page);
    const facts = page.getByTestId("valence-deletion-run-facts");
    await expect(facts).toContainText("Requested by", { timeout: 60_000 });
    const box = await facts.boundingBox();
    expect(box?.width ?? 0).toBeLessThanOrEqual(390);
    // One column: "Reason" sits below "Requested by", not beside it.
    const requestedBy = await facts.getByText("Requested by", { exact: true }).boundingBox();
    const reason = await facts.getByText("Reason", { exact: true }).boundingBox();
    expect(reason!.y).toBeGreaterThan(requestedBy!.y);
    const scrollWidth = await page.evaluate(() => document.documentElement.scrollWidth);
    expect(scrollWidth).toBeLessThanOrEqual(392);
  });

  test("pw-deletion-run-loading-skeleton", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    await page.goto(
      deletionRunPath(seeded.fixtures.schema_name, seeded.fixtures.request_deletion_run_id),
      { waitUntil: "domcontentloaded" },
    );
    // Card headings render before the run loads.
    await expect(page.getByText("What gets removed")).toBeVisible({ timeout: 60_000 });
    await expect(page.getByText("Outside Valence", { exact: true }).first()).toBeVisible();
    await waitForHydrated(page);
    await expect(page.locator("#valence-deletion-run-header")).toContainText("Deleting ", {
      timeout: 60_000,
    });
  });
});
