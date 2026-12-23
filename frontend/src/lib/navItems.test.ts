import { describe, it, expect, beforeEach } from 'vitest';
import { navItems, primaryNavItem, getNavigationConfig } from '$lib/navItems';
import { setSessionPermissionsForTest, resetSessionPermissions } from '$lib/stores/session.svelte';
import { GENERATED_NAV_ITEMS } from '$lib/generated/nav';

describe('Navigation permissions filtering (P16.2)', () => {
  beforeEach(() => {
    resetSessionPermissions();
  });

  it('super role permissions ("*") returns all navigation items', () => {
    setSessionPermissionsForTest(['*']);
    const items = navItems();
    expect(items.length).toBe(GENERATED_NAV_ITEMS.length);
    expect(items.some((i) => i.key === 'kasus')).toBe(true);
  });

  it('viewer role permissions ("kasus:view") only returns permitted items', () => {
    setSessionPermissionsForTest(['kasus:view']);
    const items = navItems();
    expect(items.length).toBeGreaterThan(0);
    expect(items.every((i) => i.permission === 'kasus:view' || !i.permission)).toBe(true);
  });

  it('empty permissions returns no restricted items', () => {
    setSessionPermissionsForTest([]);
    const items = navItems();
    expect(items.length).toBe(0);
  });

  it('primary action is pinned to the top of navigation', () => {
    setSessionPermissionsForTest(['*']);
    const config = getNavigationConfig();
    const primary = primaryNavItem();
    if (config.primaryAction) {
      expect(primary).not.toBeNull();
      expect(primary?.key).toBe(config.primaryAction);
      const items = navItems();
      expect(items[0]?.key).toBe(config.primaryAction);
      expect(items[0]?.isPrimary).toBe(true);
    }
  });
});

describe('Product menu is reachable', () => {
  const PRODUCT_KEYS = ['kasus'];
  const REMOVED_TEMPLATE_KEYS = [
    'dashboard',
    'table',
    'form',
    'cards',
    'analytics',
    'landing',
    'blog',
    'changelog',
    'docs',
    'notes'
  ];

  beforeEach(() => {
    resetSessionPermissions();
  });

  it('every product page has a menu entry that points at its route', () => {
    setSessionPermissionsForTest(['*']);
    const byKey = new Map(navItems().map((i) => [i.key, i]));
    expect([...byKey.keys()].sort()).toEqual([...PRODUCT_KEYS].sort());
    for (const key of PRODUCT_KEYS) {
      expect(byKey.get(key)?.href, `missing menu entry for "${key}"`).toBe(`/${key}`);
    }
  });

  it('a menu label is translated, not shown as a raw nav.<key> id', () => {
    setSessionPermissionsForTest(['*']);
    for (const item of navItems()) {
      expect(item.label, item.key).not.toMatch(/^nav\./);
    }
    expect(navItems()[0]?.label).toMatch(/^(Kasus|Cases)$/);
  });

  it('each menu route exists on disk and no template route is left', async () => {
    const pages = import.meta.glob('/src/routes/*/+page.svelte');
    for (const key of PRODUCT_KEYS) {
      expect(pages[`/src/routes/${key}/+page.svelte`], `no route for "${key}"`).toBeTruthy();
    }
    for (const key of REMOVED_TEMPLATE_KEYS) {
      expect(pages[`/src/routes/${key}/+page.svelte`], `template route "${key}"`).toBeUndefined();
    }
  });

  it('a viewer sees the case menu; an unrelated permission does not open it', () => {
    setSessionPermissionsForTest(['kasus:view']);
    expect(navItems().map((i) => i.key)).toEqual(['kasus']);
    setSessionPermissionsForTest(['kasus:delete']);
    expect(navItems()).toEqual([]);
  });
});

describe('Menu order and routes', () => {
  beforeEach(() => {
    resetSessionPermissions();
  });

  it('the primary action (kasus) is the first menu entry', () => {
    setSessionPermissionsForTest(['*']);
    expect(navItems()[0]?.key).toBe(getNavigationConfig().primaryAction);
    expect(navItems()[0]?.key).toBe('kasus');
  });

  it('every entry routes to /<key>; no entry owns the root path', () => {
    setSessionPermissionsForTest(['*']);
    for (const item of navItems()) {
      expect(item.href).toBe(`/${item.key}`);
    }
  });
});
