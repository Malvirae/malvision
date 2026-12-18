import { useCallback, useEffect, useRef, useState } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { netApi } from "../../lib/netApi";
import type {
  DiagDonePayload,
  DnsResult,
  NetworkDiagTarget,
  PingReply,
  PortCheckResult,
  TracerouteHop,
} from "../../types/models";
import { Button } from "../ui/Button";
import { Input } from "../ui/Input";
import { Modal } from "../ui/Modal";
import { SegmentedControl } from "../ui/SegmentedControl";
import { PingTabContent, TracerouteTabContent } from "./NetworkDiagPingTrace";
import { DnsTabContent, PortsTabContent } from "./NetworkDiagPortsDns";

type DiagTab = "ping" | "ports" | "dns" | "trace";

interface NetworkDiagnosticsModalProps {
  open: boolean;
  target: NetworkDiagTarget | null;
  onClose: () => void;
  onCopyAddress: (addr: string) => void;
}

export function NetworkDiagnosticsModal({
  open,
  target,
  onClose,
  onCopyAddress,
}: NetworkDiagnosticsModalProps) {
  const [tab, setTab] = useState<DiagTab>("ping");
  const [host, setHost] = useState("");
  const [portInput, setPortInput] = useState("3389");
  const [customPort, setCustomPort] = useState("");

  const [pingRunning, setPingRunning] = useState(false);
  const [pingReplies, setPingReplies] = useState<PingReply[]>([]);
  const [pingError, setPingError] = useState<string | null>(null);

  const [portsScanning, setPortsScanning] = useState(false);
  const [portResults, setPortResults] = useState<PortCheckResult[]>([]);
  const [portsError, setPortsError] = useState<string | null>(null);

  const [dnsLoading, setDnsLoading] = useState(false);
  const [dnsResult, setDnsResult] = useState<DnsResult | null>(null);
  const [dnsError, setDnsError] = useState<string | null>(null);

  const [traceRunning, setTraceRunning] = useState(false);
  const [traceHops, setTraceHops] = useState<TracerouteHop[]>([]);
  const [traceError, setTraceError] = useState<string | null>(null);

  const activeDiagIdRef = useRef<string | null>(null);
  const unlistenersRef = useRef<UnlistenFn[]>([]);
  const wasOpenRef = useRef(false);

  const stopActiveStream = useCallback(async () => {
    for (const fn of unlistenersRef.current) fn();
    unlistenersRef.current = [];
    if (activeDiagIdRef.current) {
      const id = activeDiagIdRef.current;
      activeDiagIdRef.current = null;
      await netApi.diagCancel(id).catch(() => {});
    }
    setPingRunning(false);
    setTraceRunning(false);
  }, []);

  useEffect(() => {
    if (open && !wasOpenRef.current) {
      setHost(target?.host ?? "127.0.0.1");
      setPortInput(String(target?.port ?? 3389));
      setCustomPort("");
      setPingReplies([]);
      setPingError(null);
      setPortResults([]);
      setPortsError(null);
      setDnsResult(null);
      setDnsError(null);
      setTraceHops([]);
      setTraceError(null);
      setTab("ping");
    }
    if (!open && wasOpenRef.current) {
      void stopActiveStream();
    }
    wasOpenRef.current = open;
  }, [open, stopActiveStream, target]);

  useEffect(() => () => void stopActiveStream(), [stopActiveStream]);

  const startPing = async (count: number) => {
    const cleanHost = host.trim();
    if (!cleanHost) return;
    await stopActiveStream();
    const diagId = `ping-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`;
    activeDiagIdRef.current = diagId;
    setPingReplies([]);
    setPingError(null);
    setPingRunning(true);

    const uReply = await listen<PingReply>(`net:ping:${diagId}`, (ev) => {
      setPingReplies((prev) => [...prev, ev.payload]);
    });
    const uDone = await listen<DiagDonePayload>(`net:ping-done:${diagId}`, (ev) => {
      setPingRunning(false);
      if (ev.payload.error) setPingError(ev.payload.error);
      for (const fn of unlistenersRef.current) fn();
      unlistenersRef.current = [];
      activeDiagIdRef.current = null;
    });
    unlistenersRef.current = [uReply, uDone];

    try {
      await netApi.diagPingStart(diagId, cleanHost, count);
    } catch (err) {
      setPingRunning(false);
      setPingError(String(err));
    }
  };

  const startTrace = async () => {
    const cleanHost = host.trim();
    if (!cleanHost) return;
    await stopActiveStream();
    const diagId = `trace-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`;
    activeDiagIdRef.current = diagId;
    setTraceHops([]);
    setTraceError(null);
    setTraceRunning(true);

    const uHop = await listen<TracerouteHop>(`net:trace:${diagId}`, (ev) => {
      setTraceHops((prev) => [...prev, ev.payload]);
    });
    const uDone = await listen<DiagDonePayload>(`net:trace-done:${diagId}`, (ev) => {
      setTraceRunning(false);
      if (ev.payload.error) setTraceError(ev.payload.error);
      for (const fn of unlistenersRef.current) fn();
      unlistenersRef.current = [];
      activeDiagIdRef.current = null;
    });
    unlistenersRef.current = [uHop, uDone];

    try {
      await netApi.diagTracerouteStart(diagId, cleanHost, 24);
    } catch (err) {
      setTraceRunning(false);
      setTraceError(String(err));
    }
  };

  const runPortsScan = async () => {
    const cleanHost = host.trim();
    if (!cleanHost) return;
    const extras: number[] = [];
    const baseP = Number(portInput);
    if (Number.isInteger(baseP) && baseP >= 1 && baseP <= 65535) extras.push(baseP);
    const customP = Number(customPort);
    if (Number.isInteger(customP) && customP >= 1 && customP <= 65535) extras.push(customP);

    setPortsScanning(true);
    setPortsError(null);
    try {
      setPortResults(await netApi.diagPorts(cleanHost, extras));
    } catch (err) {
      setPortsError(String(err));
    } finally {
      setPortsScanning(false);
    }
  };

  const runDns = async () => {
    const cleanHost = host.trim();
    if (!cleanHost) return;
    setDnsLoading(true);
    setDnsError(null);
    try {
      setDnsResult(await netApi.diagDns(cleanHost));
    } catch (err) {
      setDnsError(String(err));
    } finally {
      setDnsLoading(false);
    }
  };

  return (
    <Modal
      open={open}
      onClose={() => {
        void stopActiveStream();
        onClose();
      }}
      title={target?.name ? `Diagnostic réseau — ${target.name}` : "Diagnostic réseau"}
      subtitle="Ping & Traceroute ICMP natifs Windows, Scan TCP & Résolution DNS"
      maxWidthClass="max-w-2xl"
      footer={
        <Button
          variant="secondary"
          onClick={() => {
            void stopActiveStream();
            onClose();
          }}
        >
          Fermer
        </Button>
      }
    >
      <div className="flex flex-col gap-4">
        <div className="grid grid-cols-12 gap-3">
          <div className="col-span-9">
            <Input
              label="Hôte / IP / FQDN cible"
              mono
              value={host}
              onChange={(e) => setHost(e.target.value)}
              placeholder="192.168.1.10 ou srv.lan"
            />
          </div>
          <div className="col-span-3">
            <Input
              label="Port principal"
              type="number"
              mono
              min={1}
              max={65535}
              value={portInput}
              onChange={(e) => setPortInput(e.target.value)}
            />
          </div>
        </div>

        <SegmentedControl<DiagTab>
          value={tab}
          onChange={(next) => {
            void stopActiveStream();
            setTab(next);
          }}
          options={[
            { value: "ping", label: "Ping" },
            { value: "ports", label: "Ports TCP" },
            { value: "dns", label: "DNS" },
            { value: "trace", label: "Traceroute" },
          ]}
        />

        {tab === "ping" && (
          <PingTabContent
            running={pingRunning}
            replies={pingReplies}
            error={pingError}
            onStart={(cnt) => void startPing(cnt)}
            onStop={() => void stopActiveStream()}
          />
        )}

        {tab === "ports" && (
          <PortsTabContent
            scanning={portsScanning}
            ports={portResults}
            customPort={customPort}
            error={portsError}
            onCustomPortChange={setCustomPort}
            onScan={() => void runPortsScan()}
          />
        )}

        {tab === "dns" && (
          <DnsTabContent
            loading={dnsLoading}
            result={dnsResult}
            error={dnsError}
            onResolve={() => void runDns()}
            onCopyAddress={onCopyAddress}
          />
        )}

        {tab === "trace" && (
          <TracerouteTabContent
            running={traceRunning}
            hops={traceHops}
            error={traceError}
            onStart={() => void startTrace()}
            onStop={() => void stopActiveStream()}
          />
        )}
      </div>
    </Modal>
  );
}
