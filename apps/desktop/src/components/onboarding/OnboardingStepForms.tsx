import { FolderOpen, ShieldCheck } from "lucide-react";
import { pickVaultSavePath, pickVaultToOpen } from "../../lib/api";
import { Button } from "../ui/Button";
import { Input } from "../ui/Input";
import { ToggleSwitch } from "../ui/ToggleSwitch";

export interface SoloFormState {
  name: string;
  password: string;
  confirmPassword: string;
  rememberPc: boolean;
}

export interface JoinTeamFormState {
  path: string;
  password: string;
  rememberPc: boolean;
  readOnly: boolean;
  alsoCreatePersonal: boolean;
  personalPassword: string;
  personalConfirm: string;
}

export interface CreateTeamFormState {
  name: string;
  path: string;
  password: string;
  confirmPassword: string;
  rememberPc: boolean;
  adminPassword: string;
  adminConfirm: string;
}

export function SoloStepForm({
  state,
  onChange,
  busy,
  onSubmit,
}: {
  state: SoloFormState;
  onChange: (next: SoloFormState) => void;
  busy: boolean;
  onSubmit: () => void;
}) {
  return (
    <form
      className="flex flex-col gap-4"
      onSubmit={(e) => {
        e.preventDefault();
        onSubmit();
      }}
    >
      <Input
        label="Nom de votre espace"
        autoFocus
        value={state.name}
        onChange={(e) => onChange({ ...state, name: e.target.value })}
        placeholder="Personnel"
      />

      <div className="rounded-2xl bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3.5 flex flex-col gap-3">
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <Input
            label="Mot de passe maître (min. 8 car.)"
            type="password"
            value={state.password}
            onChange={(e) => onChange({ ...state, password: e.target.value })}
            placeholder="••••••••"
          />
          <Input
            label="Confirmation"
            type="password"
            value={state.confirmPassword}
            onChange={(e) => onChange({ ...state, confirmPassword: e.target.value })}
            placeholder="••••••••"
          />
        </div>
        <div className="flex items-center justify-between gap-3 pt-1 border-t border-[var(--border-subtle)]">
          <div>
            <div className="text-xs text-[var(--text-primary)]">
              Se souvenir sur ce PC au démarrage
            </div>
            <p className="text-[11px] text-[var(--text-muted)]">
              Le mot de passe reste exigé après chaque verrouillage
            </p>
          </div>
          <ToggleSwitch
            checked={state.rememberPc}
            ariaLabel="Se souvenir sur ce PC"
            onChange={(rememberPc) => onChange({ ...state, rememberPc })}
          />
        </div>
      </div>

      <Button
        type="submit"
        variant="primary"
        size="md"
        disabled={busy || !state.name.trim() || state.password.length < 8}
        className="w-full"
      >
        Créer mon espace et démarrer
      </Button>
    </form>
  );
}

export function JoinTeamStepForm({
  state,
  onChange,
  busy,
  onSubmit,
}: {
  state: JoinTeamFormState;
  onChange: (next: JoinTeamFormState) => void;
  busy: boolean;
  onSubmit: () => void;
}) {
  return (
    <form
      className="flex flex-col gap-4"
      onSubmit={(e) => {
        e.preventDefault();
        onSubmit();
      }}
    >
      <div className="flex items-end gap-2">
        <div className="flex-1 min-w-0">
          <Input
            label="Fichier du coffre partagé"
            mono
            value={state.path}
            onChange={(e) => onChange({ ...state, path: e.target.value })}
            placeholder="Sélectionner un fichier partagé…"
          />
        </div>
        <Button
          type="button"
          size="md"
          className="shrink-0"
          icon={<FolderOpen className="w-3.5 h-3.5" />}
          onClick={() => void pickVaultToOpen().then((p) => p && onChange({ ...state, path: p }))}
        >
          Parcourir
        </Button>
      </div>

      <Input
        label="Mot de passe du coffre"
        type="password"
        value={state.password}
        onChange={(e) => onChange({ ...state, password: e.target.value })}
        placeholder="Mot de passe maître du coffre partagé"
      />

      <div className="rounded-2xl bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3.5 flex flex-col gap-3">
        <div className="flex items-center justify-between gap-3">
          <span className="text-xs text-[var(--text-primary)]">
            Se souvenir de mon accès sur ce PC
          </span>
          <ToggleSwitch
            checked={state.rememberPc}
            ariaLabel="Se souvenir de mon accès sur ce PC"
            onChange={(rememberPc) => onChange({ ...state, rememberPc })}
          />
        </div>
        <div className="flex items-center justify-between gap-3">
          <div>
            <div className="text-xs text-[var(--text-primary)]">Accès en lecture seule</div>
            <p className="text-[11px] text-[var(--text-muted)]">
              Empêche toute modification accidentelle
            </p>
          </div>
          <ToggleSwitch
            checked={state.readOnly}
            ariaLabel="Accès en lecture seule"
            onChange={(readOnly) => onChange({ ...state, readOnly })}
          />
        </div>
        <div className="flex items-center justify-between gap-3">
          <div>
            <div className="text-xs text-[var(--text-primary)]">
              Créer aussi mon espace personnel local
            </div>
            <p className="text-[11px] text-[var(--text-muted)]">
              Garde vos favoris, notes privées et connexions personnelles prêts
            </p>
          </div>
          <ToggleSwitch
            checked={state.alsoCreatePersonal}
            ariaLabel="Créer aussi mon espace personnel local"
            onChange={(alsoCreatePersonal) => onChange({ ...state, alsoCreatePersonal })}
          />
        </div>

        {state.alsoCreatePersonal && (
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-2 border-t border-[var(--border-subtle)]">
            <Input
              label="Mot de passe personnel (min. 8 car.)"
              type="password"
              value={state.personalPassword}
              onChange={(e) => onChange({ ...state, personalPassword: e.target.value })}
              placeholder="••••••••"
            />
            <Input
              label="Confirmation"
              type="password"
              value={state.personalConfirm}
              onChange={(e) => onChange({ ...state, personalConfirm: e.target.value })}
              placeholder="••••••••"
            />
          </div>
        )}
      </div>

      <Button
        type="submit"
        variant="primary"
        size="md"
        disabled={
          busy ||
          !state.path.trim() ||
          (state.alsoCreatePersonal && state.personalPassword.length < 8)
        }
        className="w-full"
      >
        Ouvrir et démarrer
      </Button>
    </form>
  );
}

export function CreateTeamStepForm({
  state,
  onChange,
  busy,
  onSubmit,
}: {
  state: CreateTeamFormState;
  onChange: (next: CreateTeamFormState) => void;
  busy: boolean;
  onSubmit: () => void;
}) {
  return (
    <form
      className="flex flex-col gap-4"
      onSubmit={(e) => {
        e.preventDefault();
        onSubmit();
      }}
    >
      <Input
        label="Nom du coffre d'équipe"
        autoFocus
        value={state.name}
        onChange={(e) => onChange({ ...state, name: e.target.value })}
        placeholder="ex : Équipe IT"
      />

      <div className="flex items-end gap-2">
        <div className="flex-1 min-w-0">
          <Input
            label="Emplacement partagé"
            mono
            value={state.path}
            onChange={(e) => onChange({ ...state, path: e.target.value })}
            placeholder="Dossier réseau, NAS ou cloud…"
          />
        </div>
        <Button
          type="button"
          size="md"
          className="shrink-0"
          icon={<FolderOpen className="w-3.5 h-3.5" />}
          onClick={() =>
            void pickVaultSavePath("equipe.mvault").then((p) => p && onChange({ ...state, path: p }))
          }
        >
          Parcourir
        </Button>
      </div>

      <div className="rounded-2xl bg-[var(--bg-input)] border border-[var(--border-subtle)] p-3.5 flex flex-col gap-3">
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <Input
            label="Mot de passe maître (min. 8 car.)"
            type="password"
            value={state.password}
            onChange={(e) => onChange({ ...state, password: e.target.value })}
            placeholder="••••••••"
          />
          <Input
            label="Confirmation"
            type="password"
            value={state.confirmPassword}
            onChange={(e) => onChange({ ...state, confirmPassword: e.target.value })}
            placeholder="••••••••"
          />
        </div>
        <div className="flex items-center justify-between gap-3">
          <span className="text-xs text-[var(--text-secondary)]">
            Se souvenir de mon accès sur ce PC
          </span>
          <ToggleSwitch
            checked={state.rememberPc}
            ariaLabel="Se souvenir de mon accès sur ce PC"
            onChange={(rememberPc) => onChange({ ...state, rememberPc })}
          />
        </div>
      </div>

      <div className="rounded-2xl bg-[var(--bg-input)] border border-indigo-400/25 p-3.5 flex flex-col gap-2.5">
        <div className="flex items-center gap-1.5 text-xs font-medium text-[var(--text-primary)]">
          <ShieldCheck className="w-3.5 h-3.5 text-indigo-400 shrink-0" />
          Mot de passe Administrateur (garde-fou équipe, recommandé)
        </div>
        <p className="text-[11px] text-[var(--text-muted)]">
          Empêche un collègue de modifier le mot de passe du coffre partagé sans ce code admin.
        </p>
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <Input
            label="Code admin (optionnel, min. 8 car.)"
            type="password"
            value={state.adminPassword}
            onChange={(e) => onChange({ ...state, adminPassword: e.target.value })}
            placeholder="Laisser vide si non souhaité"
          />
          <Input
            label="Confirmation admin"
            type="password"
            value={state.adminConfirm}
            onChange={(e) => onChange({ ...state, adminConfirm: e.target.value })}
            placeholder="••••••••"
          />
        </div>
      </div>

      <Button
        type="submit"
        variant="primary"
        size="md"
        disabled={
          busy || !state.name.trim() || !state.path.trim() || state.password.length < 8
        }
        className="w-full"
      >
        Créer le coffre et démarrer
      </Button>
    </form>
  );
}
