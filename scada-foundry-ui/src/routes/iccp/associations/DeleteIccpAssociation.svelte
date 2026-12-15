<script lang="ts">
	import { ApplicationContext, getApplicationContext } from '#lib/contexts/ApplicationContext';
	import type { AcseListener, AcseListenerReport } from '#lib/services/ScadaForgeRequestService';
	import { Button, Heading, Input, Label, Modal, Select } from 'flowbite-svelte';

	let context = getApplicationContext();
	let { open = $bindable(false), existing = $bindable(), onsuccess = (id: string) => {} } = $props();
</script>

<Modal title="ICCP Association" form class="border" {open} outsideclose={false} onclose={() => (open = false)}>
	<Label class="text-heading mb-2.5 block text-sm font-medium">Are you sure you would like to delete the association?</Label>

	{#snippet footer()}
		<Button
			type="submit"
			color="blue"
			onclick={async () => {
				await context.getScadaForgeRequestService().deleteIccpAssociation(existing.id);
				onsuccess(existing.id);
				open = false;
			}}>Confirm</Button
		>
		<Button color="alternative" onclick={() => (open = false)}>Cancel</Button>
	{/snippet}
</Modal>
