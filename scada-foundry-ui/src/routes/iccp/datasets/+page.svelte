<script lang="ts">
	import { getApplicationContext, type ApplicationContext } from '#lib/contexts/ApplicationContext';
	import { A, Alert, Button, Card, Heading, Hr, Modal, P, Progressradial, Spinner, Table, TableBody, TableBodyCell, TableBodyRow, TableHead, TableHeadCell } from 'flowbite-svelte';
	import { PlusOutline } from 'flowbite-svelte-icons';
	import { getContext, onDestroy, onMount } from 'svelte';
	import { Tabs, TabItem } from 'flowbite-svelte';
	import type { IccpAssociation, IccpAssociationReport, IccpDatasetOperationalReport } from '#lib/services/ScadaForgeRequestService';
	import ClientDatasetTable from './ClientDatasetTable.svelte';
	import ServerDatasetTable from './ServerDatasetTable.svelte';

	let newDataset = $state(false);
	let applicationContext = getApplicationContext();

	let loading = $state(true);
	let datasets = $state<Array<IccpDatasetOperationalReport>>([]);
	let clientDatasets = $derived(datasets.filter((state) => state.source == "client"));
	let serverDatasets = $derived(datasets.filter((state) => state.source == "server"));

	function updateIccpDatasetReport(report: IccpDatasetOperationalReport, override: boolean) {
		let existingReport = datasets.find((x) => x.id == report.id);

		if (!!existingReport && override) {
			Object.assign(existingReport, report);
		} else if (!!existingReport) {
			// Do nothing
		} else {
			datasets.push(report);
		}
	}

	onMount(async () => {
		try {
			for (let report of await applicationContext.getScadaForgeRequestService().fetchIccpDatasets()) {
				updateIccpDatasetReport(report, false);
			}
			loading = false;
		} catch (e) {
			console.log(e);
		}
	});
</script>

<div class="p-10">
	<Heading tag="h3" class="mb-3">TASE.2 Associations</Heading>
	<P class="mb-2">ICCP Associations connect data centers to each other.</P>
	<P>The calling association will initiate a connection and act as an ICCP client but may also act as a server subject to negotiation.</P>
	<P>The called association will wait for a connection and act as an ICCP server but may also act as a client subject to negotiation.</P>
	<P class="mb-5">Properties on the top of each row are local and properties on the bottom of each row are remote.</P>
	<Tabs classes={{ active: 'p-4 text-white bg-blue-500 rounded-t-lg dark:bg-blue-600 dark:text-white' }}>
		<TabItem open title="Client">
			<div class="mb-2 flex justify-between">
				<Heading tag="h3">Calling Associations</Heading>
				<Button color="blue" onclick={() => (newTaseCalling = true)}>Create</Button>
			</div>
			<ClientDatasetTable
				{loading}
				{clientDatasets}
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
			></ClientDatasetTable>
		</TabItem>
		<TabItem title="Server">
			<div class="mb-2 flex justify-between">
				<Heading tag="h3">Called Associations</Heading>
				<Button color="blue" onclick={() => (newTaseCalled = true)}>Create</Button>
			</div>
			<ServerDatasetTable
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
			></ServerDatasetTable>
		</TabItem>
	</Tabs>
</div>

<!-- <EditCallingAssociation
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
/> -->
