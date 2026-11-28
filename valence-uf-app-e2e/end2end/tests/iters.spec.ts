import { test, expect, seedAuth, waitForHydrated, ITER_LAB_SCHEMA } from "./fixtures";

test.use({ timezoneId: "UTC" });

function iterRunPath(schema: string, runId: string) {
  return `/valence/schema/${encodeURIComponent(schema)}/iter/${encodeURIComponent(runId)}`;
}

test.describe("pw-valence-iters", () => {
  test("pw-iter-index-happy", async ({ page }) => {
    await seedAuth(page, "admin");
    await page.goto("/valence/iters", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("valence-iter-index-page")).toBeVisible({
      timeout: 60_000,
    });
  });

  test("pw-iter-run-detail-happy", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    await page.goto(iterRunPath(seeded.fixtures.schema_name, seeded.fixtures.iter_run_id), {
      waitUntil: "domcontentloaded",
    });
    await waitForHydrated(page);
    await expect(page.getByTestId("valence-iter-run-page")).toBeVisible({
      timeout: 60_000,
    });
    const header = page.locator("#valence-iter-run-header");
    await expect(header).toContainText(`${seeded.fixtures.iter_name} on ${seeded.fixtures.schema_name}`, {
      timeout: 60_000,
    });
    await expect(header).toContainText(`Run ${seeded.fixtures.iter_run_id.slice(0, 6)}…`);
    await expect(header).toContainText("started by");
    await expect(page.locator("#valence-iter-run-breadcrumb")).toContainText("Iters");
    for (const label of ["Rows", "Changed", "Skipped", "Failed"]) {
      await expect(page.locator("#valence-iter-run-stats")).toContainText(label);
    }
    await expect(page.getByText("Run not found")).toHaveCount(0);
  });

  test("pw-iter-run-detail-sad-unknown", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    await page.goto(iterRunPath(seeded.fixtures.schema_name, "__valence_e2e_missing_iter__"), {
      waitUntil: "domcontentloaded",
    });
    await waitForHydrated(page);
    await expect(page.getByTestId("valence-iter-run-page")).toBeVisible({
      timeout: 60_000,
    });
    await expect(page.getByText("Run not found")).toBeVisible({ timeout: 60_000 });
  });

  test("pw-iter-start-hidden-without-admin", async ({ page }) => {
    await seedAuth(page, "outsider");
    await page.goto(`/valence/schema/${ITER_LAB_SCHEMA}`, { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    const card = page.locator("#valence-schema-iter-start");
    await expect(card).toContainText("LabNoopIter", { timeout: 60_000 });
    await expect(card).toContainText(
      "Starting an iter needs ValenceAdmin. A site owner grants it in Gauge.",
    );
    await expect(page.getByTestId("valence-schema-iter-start-button")).toHaveCount(0);
  });

  test("pw-iter-start-disabled-without-chronon", async ({ page }) => {
    await seedAuth(page, "admin");
    await page.goto(`/valence/schema/${ITER_LAB_SCHEMA}`, { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    const warning = page.getByTestId("valence-iter-host-warning");
    await expect(warning).toContainText("Iters can't start on this host", { timeout: 60_000 });
    await expect(warning).toContainText("Chronon");
    await expect(warning.getByRole("button", { name: "Setup guide" })).toBeVisible();
    const start = page.getByTestId("valence-schema-iter-start-button").getByRole("button", {
      name: "Start",
    });
    await expect(start).toBeVisible();
    await expect(start).toBeDisabled();
    await expect(page.getByTestId("valence-needs-admin")).toHaveCount(0);
    // No run row is written: the recent runs table stays empty.
    await expect(page.locator("#valence-schema-iter-runs")).toContainText("No runs yet.");
  });

  test("pw-iter-run-cancel-through-dialog", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    await page.goto(
      iterRunPath(seeded.fixtures.schema_name, seeded.fixtures.pending_iter_run_id),
      { waitUntil: "domcontentloaded" },
    );
    await waitForHydrated(page);
    const cancel = page.getByTestId("valence-iter-run-cancel-button").getByRole("button", {
      name: "Cancel run",
    });
    await expect(cancel).toBeVisible({ timeout: 60_000 });
    await cancel.click();
    const dialog = page.getByTestId("valence-iter-run-cancel-dialog");
    await expect(dialog).toContainText("nothing is rolled back");
    await page.getByRole("button", { name: "Keep running" }).click();
    await expect(dialog).toBeHidden();

    await cancel.click();
    await page.getByRole("dialog").getByRole("button", { name: "Cancel run" }).click();
    // Iter run rows only take System writes and valence-platform has no cancel API yet, so a
    // user actor's cancel is refused upstream. Either way the result shows at once.
    await expect(
      page.getByTestId("valence-iter-run-cancel-result").or(page.getByTestId("valence-action-error")),
    ).toBeVisible({ timeout: 30_000 });
  });

  test("pw-iter-run-cancel-hidden-without-admin", async ({ page }) => {
    const seeded = await seedAuth(page, "outsider");
    await page.goto(
      iterRunPath(seeded.fixtures.schema_name, seeded.fixtures.pending_iter_run_id),
      { waitUntil: "domcontentloaded" },
    );
    await waitForHydrated(page);
    await expect(page.locator("#valence-iter-run-cancel")).toContainText(
      "Cancelling a run needs ValenceAdmin.",
      { timeout: 60_000 },
    );
    await expect(page.getByTestId("valence-iter-run-cancel-button")).toHaveCount(0);
  });

  test("pw-iter-run-completed-has-no-cancel", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    await page.goto(
      iterRunPath(seeded.fixtures.schema_name, seeded.fixtures.completed_iter_run_id),
      { waitUntil: "domcontentloaded" },
    );
    await waitForHydrated(page);
    await expect(page.locator("#valence-iter-run-header")).toContainText("Completed", {
      timeout: 60_000,
    });
    await expect(page.locator("#valence-iter-run-progress")).toContainText("40 of 40 rows.");
    await expect(page.getByTestId("valence-iter-run-cancel-button")).toHaveCount(0);
    await expect(page.getByTestId("valence-needs-admin")).toHaveCount(0);
  });

  test("pw-iter-run-loading-skeleton", async ({ page }) => {
    const seeded = await seedAuth(page, "admin");
    await page.route("**/api/**get_iter_run**", async (route) => {
      await new Promise((r) => setTimeout(r, 1500));
      await route.continue();
    });
    await page.goto(iterRunPath(seeded.fixtures.schema_name, seeded.fixtures.iter_run_id), {
      waitUntil: "domcontentloaded",
    });
    // Headings render at once; only the data slots wait.
    await expect(page.getByText("Row errors", { exact: true })).toBeVisible({ timeout: 60_000 });
    await expect(page.getByText("Batches", { exact: true })).toBeVisible();
    await waitForHydrated(page);
    await expect(page.locator("#valence-iter-run-header")).toContainText("started by", {
      timeout: 60_000,
    });
  });
});
