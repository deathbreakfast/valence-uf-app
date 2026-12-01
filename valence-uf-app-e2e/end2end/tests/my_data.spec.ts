import { readFile } from "node:fs/promises";
import { test, expect, seedAuth, seedStorage, waitForHydrated, expandShellNav } from "./fixtures";

// Fixture records `admin` owns (valence-uf-app-e2e/src/e2e_valence.rs).
const MY_NOTE_IDS = ["e2e-my-note-1", "e2e-my-note-2"];
const MY_BOOKMARK_ID = "e2e-my-bookmark-1";

test.use({ timezoneId: "UTC" });

test.describe("pw-valence-my-data", () => {
  test("pw-my-data-nav-opens-page", async ({ page }) => {
    await seedAuth(page, "admin");
    await page.goto("/valence", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expandShellNav(page);
    await page.getByTestId("nav-my-data").click();
    await expect(page).toHaveURL(/\/valence\/me$/);
    await expect(page.getByTestId("valence-my-data-page")).toBeVisible({ timeout: 60_000 });
    await expect(page.getByTestId("valence-my-data-page")).toContainText(
      "Everything Valence stores that you own",
    );
  });

  test("pw-my-data-lists-owned-records-by-schema", async ({ page }) => {
    await seedAuth(page, "admin");
    await page.goto("/valence/me", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);

    const notes = page.getByTestId("my-data-schema-e2e_note");
    await expect(notes).toBeVisible({ timeout: 60_000 });
    await expect(notes.getByText("e2e_note · 2")).toBeVisible();
    await expect(notes.getByTestId("my-data-why-kept")).toContainText("Why it's kept");
    await expect(notes.getByTestId("my-data-why-kept")).not.toContainText("**");
    await expect(notes.getByTestId("my-data-retention")).not.toBeEmpty();
    await expect(notes.getByRole("link", { name: "Order name badges" })).toBeVisible();
    for (const id of MY_NOTE_IDS) {
      await expect(notes.locator(`a[href="/valence/schema/e2e_note/id/${id}"]`)).toHaveCount(1);
    }

    const bookmarks = page.getByTestId("my-data-schema-e2e_bookmark");
    await expect(bookmarks.getByText("e2e_bookmark · 1")).toBeVisible();
    await expect(
      bookmarks.locator(`a[href="/valence/schema/e2e_bookmark/id/${MY_BOOKMARK_ID}"]`),
    ).toHaveCount(1);

    await expect(page.getByTestId("my-data-stats")).toContainText("Records you own");
    await expect(page.getByTestId("my-data-account")).toContainText("Deleting your account");
    await expect(page.getByRole("link", { name: "Open Account Settings" })).toHaveAttribute(
      "href",
      "/user/account-settings",
    );
  });

  test("pw-my-data-download-has-only-own-records", async ({ page }) => {
    await seedAuth(page, "admin");
    await page.goto("/valence/me", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("my-data-schema-e2e_note")).toBeVisible({ timeout: 60_000 });

    const downloadPromise = page.waitForEvent("download");
    await page.getByTestId("my-data-download").getByRole("button").click();
    const download = await downloadPromise;
    expect(download.suggestedFilename()).toBe("valence-your-data.json");
    const path = await download.path();
    const doc = JSON.parse(await readFile(path, "utf8")) as {
      user: string;
      schemas: Record<string, Array<{ id: unknown }>>;
    };
    expect(doc.user).toContain("admin");
    const noteIds = (doc.schemas.e2e_note ?? []).map((r) => JSON.stringify(r.id));
    for (const id of MY_NOTE_IDS) {
      expect(noteIds.some((t) => t.includes(id))).toBeTruthy();
    }
    expect(JSON.stringify(doc.schemas.e2e_bookmark ?? [])).toContain(MY_BOOKMARK_ID);
    // The outsider's user row is never in admin's copy.
    expect(JSON.stringify(doc)).not.toContain("outsider");
  });

  test("pw-my-data-empty-for-user-with-none", async ({ page }) => {
    await seedAuth(page, "outsider");
    await page.goto("/valence/me", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await expect(page.getByTestId("my-data-empty")).toContainText(
      "Valence holds no records that you own",
      { timeout: 60_000 },
    );
  });

  test("pw-my-data-error-offers-try-again", async ({ page }) => {
    await seedAuth(page, "admin");
    let failed = false;
    await page.route(/\/api\/get_my_data/, async (route) => {
      if (!failed) {
        failed = true;
        await route.fulfill({ status: 500, body: "ServerError|io: valence unavailable" });
        return;
      }
      await route.continue();
    });
    // SSR would answer a direct visit itself; open the page from the dashboard so
    // the server fn runs in the browser and goes through the route.
    await page.goto("/valence", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    await page.getByTestId("dashboard-my-data-card").getByRole("link", { name: "Open your data" }).click();
    const error = page.getByTestId("my-data-error");
    await expect(error).toBeVisible({ timeout: 60_000 });
    await error.getByRole("button", { name: "Try again" }).click();
    await expect(page.getByTestId("my-data-schema-e2e_note")).toBeVisible({ timeout: 60_000 });
  });

  test("pw-my-data-mobile-390", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await seedAuth(page, "admin");
    await page.goto("/valence/me", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    const notes = page.getByTestId("my-data-schema-e2e_note");
    await expect(notes.getByTestId("my-data-records-list")).toBeVisible({ timeout: 60_000 });
    await expect(notes.getByTestId("my-data-records-table")).toHaveCount(0);
    const stats = page.getByTestId("my-data-stats");
    const width = await stats.evaluate((el) => el.scrollWidth <= el.clientWidth + 1);
    expect(width).toBeTruthy();
  });

  test("pw-my-data-storage-by-schema", async ({ page }) => {
    await seedAuth(page, "admin");
    await seedStorage(page, "measured", { price_per_gb_month: 0.023 });
    await page.goto("/valence/me", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);

    const card = page.getByTestId("my-data-storage");
    await expect(card).toContainText("Your storage", { timeout: 60_000 });
    const stats = card.getByTestId("my-data-storage-stats");
    await expect(stats).toContainText("About (size)");
    await expect(stats).toContainText("44 MB");
    await expect(stats).toContainText("Cost a month");
    await expect(stats).toContainText("under $0.01");

    const table = card.getByTestId("my-data-storage-table");
    for (const header of ["Schema", "Records", "Size", "Worked out from"]) {
      await expect(table.getByRole("columnheader", { name: header })).toBeVisible();
    }
    const row = table.getByRole("row", { name: /notification/ });
    await expect(row).toContainText("18402");
    await expect(row).toContainText("44 MB");
    await expect(row).toContainText("1.7 KB a record on average");

    const caption = card.getByTestId("my-data-storage-caption");
    await expect(caption).toContainText(
      "An estimate: your records times each schema's average record size, measured",
    );
    await expect(caption.locator("time[datetime]")).toHaveCount(1);
    await expect(caption).toContainText("2 copies at $0.023 a GB each month");

    // The card sits after the stat cards and before the account bar.
    const order = await page.evaluate(() => {
      const top = (id: string) =>
        document.querySelector(`[data-testid="${id}"]`)!.getBoundingClientRect().top;
      return [top("my-data-stats"), top("my-data-storage"), top("my-data-account")];
    });
    expect(order[0]).toBeLessThan(order[1]);
    expect(order[1]).toBeLessThan(order[2]);
  });

  test("pw-my-data-storage-not-measured-yet", async ({ page }) => {
    await seedAuth(page, "admin");
    await seedStorage(page, "empty");
    await page.goto("/valence/me", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);

    const card = page.getByTestId("my-data-storage");
    const note = card.getByTestId("my-data-storage-not-measured");
    await expect(note).toContainText(/Your \d+ records are counted, but their size isn't known yet/, {
      timeout: 60_000,
    });
    await expect(note.locator("time[datetime]")).toHaveCount(1);
    await expect(card.getByTestId("my-data-storage-stats")).toHaveCount(0);
    const table = card.getByTestId("my-data-storage-table");
    await expect(table.getByRole("row", { name: /e2e_note/ })).toContainText("After the first run");
    await expect(table.getByRole("row", { name: /e2e_note/ })).toContainText("2");
  });

  test("pw-my-data-storage-mobile-390", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await seedAuth(page, "admin");
    await seedStorage(page, "measured", { price_per_gb_month: 0.023 });
    await page.goto("/valence/me", { waitUntil: "domcontentloaded" });
    await waitForHydrated(page);
    const card = page.getByTestId("my-data-storage");
    const list = card.getByTestId("my-data-storage-list");
    await expect(list).toBeVisible({ timeout: 60_000 });
    await expect(card.getByTestId("my-data-storage-table")).toHaveCount(0);
    await expect(list).toContainText("notification");
    await expect(list).toContainText("1.7 KB a record on average");
    const fits = await card.evaluate((el) => el.scrollWidth <= el.clientWidth + 1);
    expect(fits).toBeTruthy();
  });
});
