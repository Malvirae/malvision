import { FolderOpen } from "lucide-react";
import { pickVaultSavePath, pickVaultToOpen } from "../../lib/api";
import { Button } from "../ui/Button";
import { Input } from "../ui/Input";
import { ToggleSwitch } from "../ui/ToggleSwitch";

export interface SoloFormState {
  name: string;
  protect: boolean;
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
}

export interface CreateTeamFormState {
  name: string;
  path: string;
  protect: boolean;
  password: string;
  confirmPassword: string;
  rememberPc: boolean;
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
        <div className="flex items-center justify-between gap-3">
          <div>
            <div className="text-xs font-medium text-[var(--text-primary)]">
              Protéger par un mot de passe maître
            </div>
            {!state.protect && (
              <p className="text-[11px] text-[var(--text-muted)] mt-0.5">
                Ouverture directe sur ce PC, protégeable à tout moment
              </p>
            )}
          </div>
          <ToggleSwitch
            checked={state.protect}
            ariaLabel="Protéger par un mot de passe maître"
            onChange={(protect) => onChange({ ...state, protect })}
          />
        </div>

        {state.protect && (
          <div className="flex flex-col gap-3 pt-2 border-t border-[var(--border-subtle)]">
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <Input
                label="Mot de passe"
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
        )}
      </div>

      <Button
        type="submit"
        variant="primary"
        size="md"
        disabled={busy || !state.name.trim()}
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
        placeholder="Laisser vide si le coffre n'est pas protégé"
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
      </div>

      <Button
        type="submit"
        variant="primary"
        size="md"
        disabled={busy || !state.path.trim()}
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
        <div className="flex items-center justify-between gap-3">
          <span className="text-xs font-medium text-[var(--text-primary)]">
            Protéger par un mot de passe d&apos;équipe
          </span>
          <ToggleSwitch
            checked={state.protect}
            ariaLabel="Protéger par un mot de passe d'équipe"
            onChange={(protect) => onChange({ ...state, protect })}
          />
        </div>

        {state.protect && (
          <div className="flex flex-col gap-3 pt-2 border-t border-[var(--border-subtle)]">
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <Input
                label="Mot de passe"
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
        )}
      </div>

      <Button
        type="submit"
        variant="primary"
        size="md"
        disabled={busy || !state.name.trim() || !state.path.trim()}
        className="w-full"
      >
        Créer le coffre et démarrer
      </Button>
    </form>
  );
}
