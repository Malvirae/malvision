import { useState } from "react";
import { Copy, Edit3, KeyRound, Plus, Trash2, User, Users } from "lucide-react";
import type { Credential, CredentialKind, VaultSummary } from "../../types/models";
import type { CreateCredentialRequest, UpdateCredentialRequest } from "../../types/requests";
import { PillBadge } from "../ui/Badge";
import { Button } from "../ui/Button";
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
  const [vaultId, setVaultId] = useState(personalVaultId);
  const [name, setName] = useState("");
  const [kind, setKind] = useState<CredentialKind>("password");
  const [username, setUsername] = useState("");
  const [domain, setDomain] = useState("");
  const [secret, setSecret] = useState("");
  const [description, setDescription] = useState("");
  const [busy, setBusy] = useState(false);

  const writableVaults = vaults.filter((v) => v.status === "unlocked" && !v.is_read_only);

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
      <div className="grid grid-cols-1 md:grid-cols-5 gap-4">
        <div className="md:col-span-3 flex flex-col gap-2 max-h-96 overflow-y-auto pr-1">
          {credentials.length === 0 ? (
            <div className="text-xs text-[var(--text-muted)] py-8 text-center">
              Aucun identifiant enregistré.
            </div>
          ) : (
            credentials.map((cred) => {
              const v = vaults.find((x) => x.id === cred.vault_id);
              return (
                <div
                  key={cred.id}
                  className="rounded-lg bg-[var(--bg-surface)] border border-[var(--border-subtle)] p-2.5 flex items-center justify-between gap-2"
                >
                  <div className="min-w-0">
                    <div className="flex items-center gap-1.5">
                      <KeyRound className="w-3.5 h-3.5 text-[var(--accent-hover)] shrink-0" />
                      <span className="text-xs font-semibold text-[var(--text-primary)] truncate">
                        {cred.name}
                      </span>
                      <PillBadge tone={v?.kind === "shared" ? "neutral" : "indigo"}>
                        <span className="inline-flex items-center gap-1 max-w-28" title={v?.name}>
                          {v?.kind === "shared" ? (
                            <Users className="w-2.5 h-2.5 shrink-0 opacity-80" />
                          ) : (
                            <User className="w-2.5 h-2.5 shrink-0 opacity-80" />
                          )}
                          <span className="truncate">{v?.name ?? "Coffre"}</span>
                        </span>
                      </PillBadge>
                    </div>
                    <div className="font-mono-code text-[11px] text-[var(--text-secondary)] mt-0.5 truncate">
                      {cred.domain ? `${cred.domain}\\` : ""}
                      {cred.username || "—"}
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
            <label className="flex flex-col gap-1 text-xs">
              <span className="font-medium text-[var(--text-secondary)]">Coffre</span>
              <select
                value={vaultId}
                onChange={(e) => setVaultId(e.target.value)}
                className="h-8 px-2 rounded-md bg-[var(--bg-surface)] border border-[var(--border-strong)] text-xs"
              >
                {writableVaults.map((v) => (
                  <option key={v.id} value={v.id}>
                    {v.name}
                  </option>
                ))}
              </select>
            </label>
          )}

          <Input label="Nom" value={name} onChange={(e) => setName(e.target.value)} />
          <label className="flex flex-col gap-1 text-xs">
            <span className="font-medium text-[var(--text-secondary)]">Type</span>
            <select
              value={kind}
              onChange={(e) => setKind(e.target.value as CredentialKind)}
              className="h-8 px-2 rounded-md bg-[var(--bg-surface)] border border-[var(--border-strong)] text-xs"
            >
              <option value="password">Mot de passe</option>
              <option value="ssh_key">Clé SSH</option>
              <option value="token">Token / API</option>
            </select>
          </label>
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
    </Modal>
  );
}
