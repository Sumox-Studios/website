"use client";

import { useEffect, useId, useRef, useState } from "react";
import { CheckCircle2Icon, LoaderCircleIcon, SendIcon } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";
import { siteConfig } from "@/lib/site";
import type { ApiEnvelope, ContactAccepted } from "@/types/api";

type Fields = { name: string; email: string; subject: string; message: string };
type Errors = Partial<Record<keyof Fields, string>>;

const EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]{2,}$/;

export function validateContact(f: Fields): Errors {
  const e: Errors = {};
  const name = f.name.trim();
  if (!name) e.name = "Name is required";
  else if (name.length > 100) e.name = "Name must be at most 100 characters";
  const email = f.email.trim();
  if (!email) e.email = "Email is required";
  else if (email.length > 254 || !EMAIL_RE.test(email)) e.email = "Enter a valid email address";
  const subject = f.subject.trim();
  if (subject.length < 3) e.subject = "Subject must be at least 3 characters";
  else if (subject.length > 150) e.subject = "Subject must be at most 150 characters";
  const message = f.message.trim();
  if (message.length < 20) e.message = "Message must be at least 20 characters";
  else if (message.length > 5000) e.message = "Message must be at most 5000 characters";
  return e;
}

const empty: Fields = { name: "", email: "", subject: "", message: "" };

export function ContactForm() {
  const id = useId();
  const [fields, setFields] = useState<Fields>(empty);
  const [errors, setErrors] = useState<Errors>({});
  const [touched, setTouched] = useState<Partial<Record<keyof Fields, boolean>>>({});
  const [status, setStatus] = useState<"idle" | "submitting" | "success">("idle");
  const [honeypot, setHoneypot] = useState("");
  const startedAt = useRef<number>(0);

  useEffect(() => {
    startedAt.current = Date.now();
  }, []);

  function set<K extends keyof Fields>(key: K, value: string) {
    const next = { ...fields, [key]: value };
    setFields(next);
    if (touched[key]) setErrors(validateContact(next));
  }

  function blur(key: keyof Fields) {
    setTouched((t) => ({ ...t, [key]: true }));
    setErrors(validateContact(fields));
  }

  async function onSubmit(e: React.FormEvent<HTMLFormElement>) {
    e.preventDefault();
    const v = validateContact(fields);
    setErrors(v);
    setTouched({ name: true, email: true, subject: true, message: true });
    if (Object.keys(v).length > 0) {
      toast.error("Please fix the highlighted fields.");
      return;
    }
    setStatus("submitting");
    try {
      const res = await fetch(`${siteConfig.apiUrl}/v1/contact`, {
        method: "POST",
        headers: { "Content-Type": "application/json", Accept: "application/json" },
        body: JSON.stringify({ ...fields, website: honeypot, started_at: startedAt.current }),
      });
      const body = (await res.json().catch(() => null)) as ApiEnvelope<ContactAccepted> | null;
      if (res.ok && body?.success) {
        setStatus("success");
        setFields(empty);
        setTouched({});
        toast.success("Message sent. Thank you for reaching out!");
        return;
      }
      if (body && !body.success) {
        if (body.error.details?.length) {
          const serverErrors: Errors = {};
          for (const d of body.error.details) serverErrors[d.field as keyof Fields] = d.message;
          setErrors(serverErrors);
        }
        toast.error(body.error.message);
      } else {
        toast.error("Something went wrong. Please try again later.");
      }
    } catch {
      toast.error("The message could not be sent. Check your connection and try again.");
    }
    setStatus("idle");
  }

  if (status === "success") {
    return (
      <div className="flex flex-col items-center rounded-xl border bg-card px-6 py-14 text-center" role="status">
        <CheckCircle2Icon className="size-10 text-success" aria-hidden="true" />
        <h2 className="mt-4 text-xl font-semibold">Message sent</h2>
        <p className="mt-2 max-w-sm text-sm text-muted-foreground">
          Thanks for getting in touch. Your message has been received.
        </p>
        <Button variant="outline" className="mt-6" onClick={() => setStatus("idle")}>
          Send another message
        </Button>
      </div>
    );
  }

  const field = (key: keyof Fields) => ({
    id: `${id}-${key}`,
    name: key,
    value: fields[key],
    onBlur: () => blur(key),
    "aria-invalid": errors[key] ? true : undefined,
    "aria-describedby": errors[key] ? `${id}-${key}-error` : undefined,
  });

  const errorText = (key: keyof Fields) =>
    errors[key] ? (
      <p id={`${id}-${key}-error`} className="text-sm text-destructive">
        {errors[key]}
      </p>
    ) : null;

  return (
    <form onSubmit={onSubmit} noValidate className="space-y-5 rounded-xl border bg-card p-6 sm:p-8">
      <div className="grid gap-5 sm:grid-cols-2">
        <div className="space-y-2">
          <Label htmlFor={`${id}-name`}>Name</Label>
          <Input {...field("name")} autoComplete="name" maxLength={100} required onChange={(e) => set("name", e.target.value)} />
          {errorText("name")}
        </div>
        <div className="space-y-2">
          <Label htmlFor={`${id}-email`}>Email</Label>
          <Input
            {...field("email")}
            type="email"
            autoComplete="email"
            maxLength={254}
            required
            onChange={(e) => set("email", e.target.value)}
          />
          {errorText("email")}
        </div>
      </div>
      <div className="space-y-2">
        <Label htmlFor={`${id}-subject`}>Subject</Label>
        <Input {...field("subject")} maxLength={150} required onChange={(e) => set("subject", e.target.value)} />
        {errorText("subject")}
      </div>
      <div className="space-y-2">
        <div className="flex items-center justify-between">
          <Label htmlFor={`${id}-message`}>Message</Label>
          <span className="text-xs tabular-nums text-muted-foreground">{fields.message.length}/5000</span>
        </div>
        <Textarea
          {...field("message")}
          rows={7}
          maxLength={5000}
          required
          onChange={(e) => set("message", e.target.value)}
        />
        {errorText("message")}
      </div>

      {/* Honeypot: hidden from people and assistive technology, often filled by bots. */}
      <div aria-hidden="true" className="absolute -left-[9999px] h-0 w-0 overflow-hidden">
        <label htmlFor={`${id}-website`}>Website</label>
        <input
          id={`${id}-website`}
          name="website"
          type="text"
          tabIndex={-1}
          autoComplete="off"
          value={honeypot}
          onChange={(e) => setHoneypot(e.target.value)}
        />
      </div>

      <div className="flex flex-col-reverse items-start justify-between gap-4 sm:flex-row sm:items-center">
        <p className="text-xs text-muted-foreground">
          Your message is stored securely and only used to reply to you.
        </p>
        <Button type="submit" variant="brand" size="lg" disabled={status === "submitting"}>
          {status === "submitting" ? (
            <LoaderCircleIcon className="animate-spin" aria-hidden="true" />
          ) : (
            <SendIcon aria-hidden="true" />
          )}
          {status === "submitting" ? "Sending…" : "Send message"}
        </Button>
      </div>
    </form>
  );
}
