<script lang="ts">
  import * as Alert from "$lib/components/ui/alert";
  import * as Dialog from "$lib/components/ui/dialog";
  import * as Field from "$lib/components/ui/field";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import CircleAlertIcon from "@lucide/svelte/icons/circle-alert";
  import { MAX_TIMER_MINUTES, type Simulation } from "$lib/api";
  import { errorMessage } from "$lib/errors";

  let {
    simulation,
    onclose,
    onset
  }: {
    simulation: Simulation | null;
    onclose: () => void;
    /** `null` removes the timer. On error the dialog stays open and shows it. */
    onset: (appId: string, durationSecs: number | null) => Promise<void>;
  } = $props();

  let minutes = $state(10);

  /** The last failure, kept with its simulation so that editing another one hides it. */
  let failure = $state<{ simulation: Simulation; message: string } | null>(null);
  const error = $derived(
    failure !== null && failure.simulation === simulation ? failure.message : null
  );

  const valid = $derived(Number.isInteger(minutes) && minutes >= 1 && minutes <= MAX_TIMER_MINUTES);

  async function set(target: Simulation, durationSecs: number | null) {
    failure = null;
    try {
      await onset(target.appId, durationSecs);
    } catch (err) {
      failure = { simulation: target, message: errorMessage(err) };
    }
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (simulation && valid) void set(simulation, minutes * 60);
  }
</script>

<Dialog.Root
  bind:open={
    () => simulation !== null,
    (open) => {
      if (!open) onclose();
    }
  }
>
  <Dialog.Content>
    {#if simulation}
      <form class="flex flex-col gap-6" onsubmit={submit}>
        <Dialog.Header>
          <Dialog.Title>Auto-stop timer</Dialog.Title>
          <Dialog.Description>{simulation.appName}</Dialog.Description>
        </Dialog.Header>

        <Field.Field data-invalid={!valid || undefined}>
          <Field.FieldLabel for="timer-minutes">Stop in (minutes)</Field.FieldLabel>
          <Input
            id="timer-minutes"
            type="number"
            min={1}
            max={MAX_TIMER_MINUTES}
            step={1}
            bind:value={minutes}
            aria-invalid={!valid || undefined}
          />
        </Field.Field>

        {#if error}
          <Alert.Root variant="destructive">
            <CircleAlertIcon />
            <Alert.Title>Could not change the timer</Alert.Title>
            <Alert.Description>{error}</Alert.Description>
          </Alert.Root>
        {/if}

        <Dialog.Footer>
          {#if simulation.stopAt !== null}
            <Button
              type="button"
              variant="ghost"
              class="sm:mr-auto"
              onclick={() => simulation && void set(simulation, null)}
            >
              Remove timer
            </Button>
          {/if}
          <Button type="button" variant="outline" onclick={onclose}>Cancel</Button>
          <Button type="submit" disabled={!valid}>Set timer</Button>
        </Dialog.Footer>
      </form>
    {/if}
  </Dialog.Content>
</Dialog.Root>
