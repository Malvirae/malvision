import test from "node:test";
import assert from "node:assert/strict";
import { buildWorkspaceTree } from "../src/lib/tree.ts";

function makeFolder(id, name, opts = {}) {
  return {
    folder: {
      id,
      vault_id: "v-shared",
      parent_id: opts.parentId ?? null,
      name,
      icon: null,
      color: null,
      sort_order: opts.sortOrder ?? 0,
      sort_mode: opts.sortMode ?? null,
      notes_markdown: "",
      created_at: "2026-01-01T00:00:00Z",
      updated_at: "2026-01-01T00:00:00Z",
    },
    source_vault_id: "v-shared",
    source_vault_kind: "shared",
    vault_name: "Aloa Commun",
    is_personal_in_shared: false,
    is_orphaned_parent: false,
    is_favorite: false,
    is_pinned: false,
    personal_notes_markdown: null,
    custom_color: null,
  };
}

function makeConn(id, name, folderId, opts = {}) {
  return {
    connection: {
      id,
      vault_id: "v-shared",
      folder_id: folderId,
      credential_id: null,
      name,
      protocol: opts.protocol ?? "rdp",
      host: "10.0.0.1",
      port: 3389,
      username: null,
      protocol_config: { type: "rdp" },
      wol: null,
      tags: [],
      icon: null,
      color: null,
      is_priority: opts.isPriority ?? false,
      notes_markdown: "",
      created_at: "2026-01-01T00:00:00Z",
      updated_at: "2026-01-01T00:00:00Z",
    },
    source_vault_id: "v-shared",
    source_vault_kind: "shared",
    vault_name: "Aloa Commun",
    is_personal_in_shared: false,
    is_orphaned_parent: false,
    is_favorite: false,
    is_pinned: false,
    override_credential_id: null,
    personal_notes_markdown: null,
    custom_color: null,
    last_connected_at: opts.lastConnectedAt ?? null,
    credential_name: null,
    tag_names: [],
    has_inline_secret: false,
  };
}

const NO_FILTER = { query: "", scope: "all", protocol: "all" };

test("supports name_asc natural order (SRV-2 < SRV-10, French accents, _ prefix first)", () => {
  const folders = [makeFolder("f1", "Parc", { sortMode: "name_asc" })];
  const connections = [
    makeConn("c1", "SRV-10", "f1"),
    makeConn("c2", "Ecole", "f1"),
    makeConn("c3", "SRV-2", "f1"),
    makeConn("c4", "_Admin", "f1"),
    makeConn("c5", "Éclair", "f1"),
  ];

  const tree = buildWorkspaceTree(folders, connections, NO_FILTER);
  const parc = tree.roots.find((n) => n.folder.folder.id === "f1");
  assert.ok(parc);
  assert.deepEqual(
    parc.connections.map((c) => c.connection.name),
    ["_Admin", "Éclair", "Ecole", "SRV-2", "SRV-10"],
  );
});

test("supports name_desc on both connections and subfolders while keeping priority connections first", () => {
  const folders = [
    makeFolder("f1", "Client A", { sortMode: "name_desc" }),
    makeFolder("f1a", "Alpha", { parentId: "f1", sortOrder: 0, sortMode: "name_desc" }),
    makeFolder("f1z", "Zeta", { parentId: "f1", sortOrder: 1, sortMode: "name_desc" }),
  ];
  const connections = [
    makeConn("n1", "Norm-A", "f1", { isPriority: false }),
    makeConn("p1", "Prio-A", "f1", { isPriority: true }),
    makeConn("n2", "Norm-Z", "f1", { isPriority: false }),
    makeConn("p2", "Prio-Z", "f1", { isPriority: true }),
  ];

  const tree = buildWorkspaceTree(folders, connections, NO_FILTER);
  const clientA = tree.roots.find((n) => n.folder.folder.id === "f1");
  assert.ok(clientA);
  assert.deepEqual(
    clientA.children.map((c) => c.folder.folder.name),
    ["Zeta", "Alpha"],
  );
  assert.deepEqual(
    clientA.connections.map((c) => c.connection.name),
    ["Prio-Z", "Prio-A", "Norm-Z", "Norm-A"],
  );
});

test("supports protocol_asc grouping with natural tie-break and keeps priority connections on top", () => {
  const folders = [
    makeFolder("f1", "Multi", { sortMode: "protocol_asc" }),
    makeFolder("f1z", "Zeta", { parentId: "f1", sortOrder: 0 }),
    makeFolder("f1a", "Alpha", { parentId: "f1", sortOrder: 1 }),
  ];
  const connections = [
    makeConn("c1", "Web-1", "f1", { protocol: "web" }),
    makeConn("c2", "RDP-10", "f1", { protocol: "rdp" }),
    makeConn("c3", "RDP-2", "f1", { protocol: "rdp" }),
    makeConn("c4", "SSH-1", "f1", { protocol: "ssh" }),
    makeConn("c5", "AD-1", "f1", { protocol: "anydesk" }),
    makeConn("c6", "Prio-Web", "f1", { protocol: "web", isPriority: true }),
    makeConn("c7", "Prio-FTP", "f1", { protocol: "ftp", isPriority: true }),
  ];

  const tree = buildWorkspaceTree(folders, connections, NO_FILTER);
  const multi = tree.roots.find((n) => n.folder.folder.id === "f1");
  assert.ok(multi);
  assert.deepEqual(
    multi.children.map((c) => c.folder.folder.name),
    ["Alpha", "Zeta"],
  );
  assert.deepEqual(
    multi.connections.map((c) => c.connection.name),
    ["Prio-FTP", "Prio-Web", "AD-1", "RDP-2", "RDP-10", "SSH-1", "Web-1"],
  );
});

test("supports last_connected_desc placing never-connected items last and preserving priority group", () => {
  const folders = [makeFolder("f1", "Recents", { sortMode: "last_connected_desc" })];
  const connections = [
    makeConn("c1", "Never-B", "f1", { lastConnectedAt: null }),
    makeConn("c2", "Old", "f1", { lastConnectedAt: "2026-01-01T10:00:00Z" }),
    makeConn("c3", "Recent", "f1", { lastConnectedAt: "2026-12-20T12:00:00Z" }),
    makeConn("c4", "Never-A", "f1", { lastConnectedAt: null }),
    makeConn("c5", "Prio-Never", "f1", { isPriority: true, lastConnectedAt: null }),
    makeConn("c6", "Prio-Recent", "f1", {
      isPriority: true,
      lastConnectedAt: "2026-12-22T09:00:00Z",
    }),
  ];

  const tree = buildWorkspaceTree(folders, connections, NO_FILTER);
  const recents = tree.roots.find((n) => n.folder.folder.id === "f1");
  assert.ok(recents);
  assert.deepEqual(
    recents.connections.map((c) => c.connection.name),
    ["Prio-Recent", "Prio-Never", "Recent", "Old", "Never-A", "Never-B"],
  );
});

test("isolates sibling folder sort modes (name_desc sibling does not affect name_asc sibling)", () => {
  const folders = [
    makeFolder("f-desc", "Client A", { sortMode: "name_desc" }),
    makeFolder("f-asc", "Client B", { sortMode: "name_asc" }),
  ];
  const connections = [
    makeConn("a1", "Alpha", "f-desc"),
    makeConn("a2", "Zulu", "f-desc"),
    makeConn("b1", "Alpha", "f-asc"),
    makeConn("b2", "Zulu", "f-asc"),
  ];

  const tree = buildWorkspaceTree(folders, connections, NO_FILTER);
  const clientA = tree.roots.find((n) => n.folder.folder.id === "f-desc");
  const clientB = tree.roots.find((n) => n.folder.folder.id === "f-asc");
  assert.ok(clientA && clientB);
  assert.deepEqual(
    clientA.connections.map((c) => c.connection.name),
    ["Zulu", "Alpha"],
  );
  assert.deepEqual(
    clientB.connections.map((c) => c.connection.name),
    ["Alpha", "Zulu"],
  );
});
