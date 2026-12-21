import { useMemo, useState } from "react";
import { Copy, Edit3, KeyRound, Plus, Trash2, User, Users } from "lucide-react";
import type { Credential, CredentialKind, VaultSummary } from "../../types/models";
import type { CreateCredentialRequest, UpdateCredentialRequest } from "../../types/requests";
import { PillBadge } from "../ui/Badge";
import { Button } from "../ui/Button";
import { GlassSelect } from "../ui/GlassSelect";
import { Input } from "../ui/Input";
import { Modal } from "../ui/Modal";

interface CredentialsModalProps {
  open: boolean;
  credentials: Credential[];
  vaults: VaultSummary[];
  personalVaultId: string;
  onClose: () => void;
  onCreate: (req: CreateCredentialRequest) => Promise<void>;
  onUpdate: (req: UpdateCredentialRequest) => Promise<void>;
  onDelete: (id: string) => Promise<void>;
  onCopySecret: (credentialId: string) => void;
}

export function CredentialsModal({
  open,
  credentials,
  vaults,
  personalVaultId,
  onClose,
  onCreate,
  onUpdate,
  onDelete,
  onCopySecret,
}: CredentialsModalProps) {
  const [editing, setEditing] = useState<Credential | null>(null);
  const [vaultFilter, setVaultFilter] = useState<string>("all");
  const [vaultId, setVaultId] = useState(personalVaultId);
  const [name, setName] = useState("");
  const [kind, setKind] = useState<CredentialKind>("password");
  const [username, setUsername] = useState("");
  const [domain, setDomain] = useState("");
  const [secret, setSecret] = useState("");
  const [description, setDescription] = useState("");
  const [busy, setBusy] = useState(false);

  const writableVaults = vaults.filter((v) => v.status === "unlocked" && !v.is_read_only);
  const unlockedVaults = vaults.filter((v) => v.status === "unlocked");
  const visibleCredentials = useMemo(
    () =>
      vaultFilter === "all"
        ? credentials
        : credentials.filter((c) => c.vault_id === vaultFilter),
    [credentials, vaultFilter],
  );

  const resetForm = () => {
    setEditing(null);
    setVaultId(personalVaultId);
    setName("");
    setKind("password");
    setUsername("");
    setDomain("");
    setSecret("");
    setDescription("");
  };

  const loadEdit = (cred: Credential) => {
    setEditing(cred);
    setVaultId(cred.vault_id);
    setName(cred.name);
    setKind(cred.kind);
    setUsername(cred.username);
    setDomain(cred.domain ?? "");
    setSecret("");
    setDescription(cred.description);
  };

  const submit = async () => {
    setBusy(true);
    try {
      if (editing) {
        await onUpdate({
          id: editing.id,
          name: name.trim(),
          kind,
          username: username.trim(),
          domain: domain.trim() || null,
          secret_patch: secret ? { mode: "set", value: secret } : { mode: "keep" },
          description: description.trim(),
        });
      } else {
        await onCreate({
          vault_id: vaultId,
          name: name.trim(),
          kind,
          username: username.trim(),
          domain: domain.trim() || null,
          secret: secret || null,
          description: description.trim(),
        });
      }
      resetForm();
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal
      open={open}
      onClose={onClose}
      title="Identifiants & Secrets"
      subtitle="Chiffrés XChaCha20-Poly1305 avec liaison AAD par coffre"
      maxWidthClass="max-w-3xl"
    >
      <div className="flex flex-col gap-3">
        {unlockedVaults.length > 0 && (
          <div className="flex items-center gap-1.5 flex-wrap">
            <button
              type="button"
              onClick={() => setVaultFilter("all")}
              className={`motion-fast px-2.5 py-1 rounded-full text-[11px] font-medium border cursor-pointer ${
                vaultFilter === "all"
                  ? "bg-[var(--accent-soft)] border-[var(--accent-ring)] text-[var(--accent-hover)]"
                  : "border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--lg-card-hover-bg)]"
              }`}
            >
              Tous ({credentials.length})
            </button>
            {unlockedVaults.map((v) => {
              const count = credentials.filter((c) => c.vault_id === v.id).length;
              const active = vaultFilter === v.id;
              return (
                <button
                  key={v.id}
                  type="button"
                  onClick={() => setVaultFilter(active ? "all" : v.id)}
                  className={`motion-fast px-2.5 py-1 rounded-full text-[11px] font-medium border inline-flex items-center gap-1 cursor-pointer ${
                    active
                      ? "bg-[var(--accent-soft)] border-[var(--accent-ring)] text-[var(--accent-hover)]"
                      : "border-[var(--border-subtle)] text-[var(--text-secondary)] hover:bg-[var(--lg-card-hover-bg)]"
                  }`}
                >
                  {v.kind === "shared" ? (
                    <Users className="w-3 h-3 opacity-80 shrink-0" />
                  ) : (
                    <User className="w-3 h-3 opacity-80 shrink-0" />
                  )}
                  <span className="truncate max-w-36">{v.name}</span>
                  <span className="font-mono-code text-[10px] opacity-75">{count}</span>
                </button>
              );
            })}
          </div>
        )}

        <div className="grid grid-cols-1 md:grid-cols-5 gap-4">
          <div className="md:col-span-3 flex flex-col gap-2 max-h-96 overflow-y-auto pr-1">
            {visibleCredentials.length === 0 ? (
              <div className="text-xs text-[var(--text-muted)] py-8 text-center">
                Aucun identifiant enregistré.
              </div>
            ) : (
              visibleCredentials.map((cred) => {
                const v = vaults.find((x) => x.id === cred.vault_id);
                return (
                  <div
                    key={cred.id}
                    className="rounded-lg bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-2.5 flex items-start justify-between gap-3"
                  >
                    <div className="min-w-0 flex-1 flex flex-col gap-1">
                      <div className="flex items-start gap-1.5 min-w-0">
                        <KeyRound className="w-3.5 h-3.5 text-[var(--accent-hover)] shrink-0 mt-0.5" />
                        <span
                          title={cred.name}
                          className="text-xs font-semibold text-[var(--text-primary)] break-words line-clamp-2 leading-snug"
                        >
                          {cred.name}
                        </span>
                      </div>
                      <div className="flex items-center gap-2 flex-wrap">
                        <span className="font-mono-code text-[11px] text-[var(--text-secondary)] truncate max-w-full">
                          {cred.domain && !cred.username.includes("\\")
                            ? `${cred.domain}\\`
                            : ""}
                          {cred.username || "—"}
                        </span>
                        <PillBadge tone={v?.kind === "shared" ? "neutral" : "indigo"}>
                          <span className="inline-flex items-center gap-1 max-w-36" title={v?.name}>
                            {v?.kind === "shared" ? (
                              <Users className="w-2.5 h-2.5 shrink-0 opacity-80" />
                            ) : (
                              <User className="w-2.5 h-2.5 shrink-0 opacity-80" />
                            )}
                            <span className="truncate">{v?.name ?? "Coffre"}</span>
                          </span>
                        </PillBadge>
                      </div>
                    </div>
                    <div className="flex items-center gap-1 shrink-0">
                      {cred.has_secret && (
                        <Button
                          size="xs"
                          icon={<Copy className="w-3 h-3" />}
                          onClick={() => onCopySecret(cred.id)}
                          title="Copier le secret"
                        />
                      )}
                      <Button
                        size="xs"
                        icon={<Edit3 className="w-3 h-3" />}
                        onClick={() => loadEdit(cred)}
                      />
                      <Button
                        size="xs"
                        variant="danger"
                        icon={<Trash2 className="w-3 h-3" />}
                        onClick={() => void onDelete(cred.id)}
                      />
                    </div>
                  </div>
                );
              })
            )}
          </div>

        <div className="md:col-span-2 rounded-lg bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3 flex flex-col gap-2.5">
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold text-[var(--text-primary)]">
              {editing ? "Modifier l'identifiant" : "Nouvel identifiant"}
            </span>
            {editing && (
              <Button size="xs" variant="ghost" onClick={resetForm}>
                Nouveau
              </Button>
            )}
          </div>

          {!editing && (
            <div className="flex flex-col gap-1 text-xs">
              <span className="font-medium text-[var(--text-secondary)]">Coffre</span>
              <GlassSelect
                size="sm"
                value={vaultId}
                options={writableVaults.map((v) => ({ value: v.id, label: v.name }))}
                onChange={setVaultId}
                title="Coffre cible"
                className="w-full"
              />
            </div>
          )}

          <Input label="Nom" value={name} onChange={(e) => setName(e.target.value)} />
          <div className="flex flex-col gap-1 text-xs">
            <span className="font-medium text-[var(--text-secondary)]">Type</span>
            <GlassSelect
              size="sm"
              value={kind}
              options={[
                { value: "password", label: "Mot de passe" },
                { value: "ssh_key", label: "Clé SSH" },
                { value: "token", label: "Token / API" },
              ]}
              onChange={(val) => setKind(val as CredentialKind)}
              title="Type d'identifiant"
              className="w-full"
            />
          </div>
          <Input label="Utilisateur" mono value={username} onChange={(e) => setUsername(e.target.value)} />
          <Input label="Domaine" mono value={domain} onChange={(e) => setDomain(e.target.value)} />
          <Input
            label={editing ? "Nouveau secret (optionnel)" : "Secret"}
            type="password"
            value={secret}
            onChange={(e) => setSecret(e.target.value)}
          />
          <Input
            label="Description"
            value={description}
            onChange={(e) => setDescription(e.target.value)}
          />
          <Button
            variant="primary"
            disabled={busy || !name.trim()}
            icon={<Plus className="w-3.5 h-3.5" />}
            onClick={() => void submit()}
          >
            {editing ? "Mettre à jour" : "Ajouter"}
          </Button>
        </div>
        </div>
      </div>
    </Modal>
  );
}
