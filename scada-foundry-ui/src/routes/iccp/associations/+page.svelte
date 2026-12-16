<script lang="ts">
	import { getApplicationContext, type ApplicationContext } from '#lib/contexts/ApplicationContext';
	import { A, Alert, Button, Card, Heading, Hr, Modal, P, Progressradial, Spinner, Table, TableBody, TableBodyCell, TableBodyRow, TableHead, TableHeadCell } from 'flowbite-svelte';
	import { PlusOutline } from 'flowbite-svelte-icons';
	import { getContext, onDestroy, onMount } from 'svelte';
	import NewCallingAssociation from './EditCallingAssociation.svelte';
	import { Tabs, TabItem } from 'flowbite-svelte';
	import type { IccpAssociation, IccpAssociationReport } from '#lib/services/ScadaForgeRequestService';
	import NewCalledAssociation from './EditCalledAssociation.svelte';
	import CalledAssociationsTable from './CalledAssociationsTable.svelte';
	import CallingAssociationsTable from './CallingAssociationsTable.svelte';
	import EditCallingAssociation from './EditCallingAssociation.svelte';
	import EditCalledAssociation from './EditCalledAssociation.svelte';

	let newTaseCalled = $state(false);
	let newTaseCalling = $state(false);
	let applicationContext = getApplicationContext();

	let loading = $state(true);
	let associations = $state<Array<IccpAssociationReport>>([]);
	let clientAssociations = $derived(associations.filter((state) => Object.keys(state.source).includes('calling')));
	let serverAssociations = $derived(associations.filter((state) => Object.keys(state.source).includes('called')));

	let associationId = '';
	let itemsBacklog = [];

	function updateIccpAssociationReport(report: IccpAssociationReport, override: boolean) {
		let existingReport = associations.find((x) => x.id == report.id);

		if (!!existingReport && override) {
			Object.assign(existingReport, report);
		} else if (!!existingReport) {
			// Do nothing
		} else {
			associations.push(report);
		}
	}

	// TODO This may cause out of order updates. Need to process websocket events after fetch.
	onMount(async () => {
		// associationId = applicationContext.getScadaForgeStreamService().addListener((message) => {
		// 	if (message.kind != 'AcseListenerReportMessage') {
		// 		return;
		// 	}
		// 	updateIccpAssociationReport(message.data, true);
		// });

		try {
			for (let report of await applicationContext.getScadaForgeRequestService().fetchIccpAssociations()) {
				updateIccpAssociationReport(report, false);
			}
			loading = false;
		} catch (e) {
			console.log(e);
		}
	});

	onDestroy(async () => {
		if (!!associationId) {
			applicationContext.getScadaForgeStreamService().removeListener(associationId);
		}
	});

	// // TODO This may cause out of order updates. Need to process websocket events after fetch.
	// onMount(async () => {
	// 	listenerId = applicationContext.getScadaForgeStreamService().addListener((message) => {
	// 		if (message.kind != 'IccpAssociationStateMessage') {
	// 			return;
	// 		}
	// 		let association = associations.find((state) => state.association.id == message.data.association.id);
	// 		if (!association) {
	// 			associations.push(message.data);
	// 		} else {
	// 			Object.assign(association, { ...message.data });
	// 		}
	// 	});

	// 	try {
	// 		associations = await applicationContext.getScadaForgeRequestService().fetchIccpAssociations();
	// 		loading = false;
	// 	} catch (e) {
	// 		console.log(e);
	// 	}
	// });

	// onDestroy(async () => {
	// 	if (!!listenerId) {
	// 		applicationContext.getScadaForgeStreamService().removeListener(listenerId);
	// 	}
	// });
</script>

<div class="p-10">
	<Heading tag="h3" class="mb-3">TASE.2 Associations</Heading>
	<P class="mb-2">ICCP Associations connect data centers to each other.</P>
	<P>The calling association will initiate a connection and act as an ICCP client but may also act as a server subject to negotiation.</P>
	<P>The called association will wait for a connection and act as an ICCP server but may also act as a client subject to negotiation.</P>
	<P class="mb-5">Properties on the top of each row are local and properties on the bottom of each row are remote.</P>
	<Tabs classes={{ active: 'p-4 text-white bg-blue-500 rounded-t-lg dark:bg-blue-600 dark:text-white' }}>
		<TabItem open title="Calling">
			<div class="mb-2 flex justify-between">
				<Heading tag="h3">Calling Associations</Heading>
				<Button color="blue" onclick={() => (newTaseCalling = true)}>Create</Button>
			</div>
			<CallingAssociationsTable
				{loading}
				{clientAssociations}
				onUpdate={(association) => {
					let target = associations.find((x) => x.id == association.id);
					if (!!target) {
						Object.assign(target, association);
					}
				}}
				onDelete={(id) => {
					let target = associations.find((x) => x.id == id);
					if (!!target) {
						target.status.name = 'Deleted';
						target.status.reason = '';
					}
				}}
			></CallingAssociationsTable>
		</TabItem>
		<TabItem title="Called">
			<div class="mb-2 flex justify-between">
				<Heading tag="h3">Called Associations</Heading>
				<Button color="blue" onclick={() => (newTaseCalled = true)}>Create</Button>
			</div>
			<CalledAssociationsTable
				{loading}
				{serverAssociations}
				onUpdate={(association) => {
					let target = associations.find((x) => x.id == association.id);
					if (!!target) {
						Object.assign(target, association);
					}
				}}
				onDelete={(id) => {
					let target = associations.find((x) => x.id == id);
					if (!!target) {
						target.status.name = 'Deleted';
						target.status.reason = '';
					}
				}}
			></CalledAssociationsTable>
		</TabItem>
	</Tabs>
</div>

<EditCallingAssociation
	bind:open={newTaseCalling}
	onsuccess={(value: IccpAssociationReport) => {
		associations.push(value);
	}}
/>
<EditCalledAssociation
	bind:open={newTaseCalled}
	onsuccess={(value: IccpAssociationReport) => {
		associations.push(value);
	}}
/>
