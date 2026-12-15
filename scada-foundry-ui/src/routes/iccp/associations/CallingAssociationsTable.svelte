<script lang="ts">
	import { getApplicationContext, type ApplicationContext } from '#lib/contexts/ApplicationContext';
	import { A, Alert, Button, Card, Heading, Hr, Modal, P, Progressradial, Spinner, Table, TableBody, TableBodyCell, TableBodyRow, TableHead, TableHeadCell } from 'flowbite-svelte';
	import { PenOutline, PlusOutline, TrashBinOutline } from 'flowbite-svelte-icons';
	import { getContext, onDestroy, onMount } from 'svelte';
	import NewCallingAssociation from './EditCallingAssociation.svelte';
	import { Tabs, TabItem } from 'flowbite-svelte';
	import type { IccpAssociation, IccpAssociationReport } from '#lib/services/ScadaForgeRequestService';
	import NewCalledAssociation from './EditCalledAssociation.svelte';
	import EditCallingAssociation from './EditCallingAssociation.svelte';
	import DeleteIccpAssociation from './DeleteIccpAssociation.svelte';

	let newTaseCalled = $state(false);
	let newTaseCalling = $state(false);
	let applicationContext = getApplicationContext();

	let editIccpAssociation = $state(false);
	let deleteIccpAssociation = $state(false);
	let editIccpAssociationValue = $state<undefined | IccpAssociationReport>(undefined);

	let { loading, clientAssociations, onUpdate, onDelete }: { loading: boolean; clientAssociations: Array<IccpAssociationReport>; onUpdate: (association: IccpAssociationReport) => void; onDelete: (id: string) => void } = $props();
</script>

<Table>
	<TableHead>
		<TableHeadCell></TableHeadCell>
		<TableHeadCell>Name</TableHeadCell>
		<TableHeadCell>Enabled</TableHeadCell>
		<TableHeadCell>Version</TableHeadCell>
		<TableHeadCell>Host</TableHeadCell>
		<TableHeadCell>Port</TableHeadCell>
		<TableHeadCell>Side</TableHeadCell>
		<TableHeadCell>Domain</TableHeadCell>
		<TableHeadCell>Table</TableHeadCell>
		<TableHeadCell>AP Title</TableHeadCell>
		<TableHeadCell>AE Qualifier</TableHeadCell>
		<TableHeadCell>PSAP</TableHeadCell>
		<TableHeadCell>SSAP</TableHeadCell>
		<TableHeadCell>TSAP</TableHeadCell>
		<TableHeadCell>Status</TableHeadCell>
	</TableHead>
	<TableBody>
		{#each clientAssociations as associationState}
			<TableBodyRow>
				<TableBodyCell class="w-1" rowspan={2}>
					{#if associationState.status.name != 'Deleted'}
						<PenOutline
							class="inline cursor-pointer pr-0.5"
							onclick={() => {
								editIccpAssociationValue = { ...associationState };
								editIccpAssociation = true;
							}}
						/><TrashBinOutline
							class="inline cursor-pointer pl-0.5"
							onclick={() => {
								editIccpAssociationValue = { ...associationState };
								deleteIccpAssociation = true;
							}}
						/>
					{/if}
				</TableBodyCell>
				<TableBodyCell rowspan={2}>{associationState.name}</TableBodyCell>
				<TableBodyCell rowspan={2}>{associationState.enabled}</TableBodyCell>
				<TableBodyCell rowspan={2}>{associationState.version}</TableBodyCell>
				<TableBodyCell rowspan={2}>{'calling' in associationState.source ? associationState.source.calling.host : ''}</TableBodyCell>
				<TableBodyCell rowspan={2}>{'calling' in associationState.source ? associationState.source.calling.port : ''}</TableBodyCell>
				<TableBodyCell>Local</TableBodyCell>
				<TableBodyCell>{associationState.localDomain}</TableBodyCell>
				<TableBodyCell>{associationState.localBilateralTableId}</TableBodyCell>
				<TableBodyCell>{associationState.localDataCenterParameters.aeTitle.apTitle}</TableBodyCell>
				<TableBodyCell>{associationState.localDataCenterParameters.aeTitle.aeQualifier}</TableBodyCell>
				<TableBodyCell>{associationState.localDataCenterParameters.presentationSelector}</TableBodyCell>
				<TableBodyCell>{associationState.localDataCenterParameters.sessionSelector}</TableBodyCell>
				<TableBodyCell>{associationState.localDataCenterParameters.tsapId}</TableBodyCell>
				<TableBodyCell rowspan={2}>{associationState.status.name}</TableBodyCell>
			</TableBodyRow>
			<TableBodyRow>
				<TableBodyCell>Remote</TableBodyCell>
				<TableBodyCell>{associationState.remoteDomain}</TableBodyCell>
				<TableBodyCell>{associationState.remoteBilateralTableId}</TableBodyCell>
				<TableBodyCell>{associationState.remoteDataCenterParameters.aeTitle.apTitle}</TableBodyCell>
				<TableBodyCell>{associationState.remoteDataCenterParameters.aeTitle.aeQualifier}</TableBodyCell>
				<TableBodyCell>{associationState.remoteDataCenterParameters.presentationSelector}</TableBodyCell>
				<TableBodyCell>{associationState.remoteDataCenterParameters.sessionSelector}</TableBodyCell>
				<TableBodyCell>{associationState.remoteDataCenterParameters.tsapId}</TableBodyCell>
			</TableBodyRow>
		{/each}
		{#if loading}
			<TableBodyRow>
				<TableBodyCell class="text-center" colspan={12}><Spinner class="m-auto" type="bars" color="blue" /></TableBodyCell>
			</TableBodyRow>
		{/if}
		{#if !loading && clientAssociations.length == 0}
			<TableBodyRow>
				<TableBodyCell class="text-center" colspan={12}>Empty</TableBodyCell>
			</TableBodyRow>
		{/if}
	</TableBody>
</Table>

<EditCallingAssociation bind:open={editIccpAssociation} existing={editIccpAssociationValue} onsuccess={(value: IccpAssociationReport) => onUpdate(value)}></EditCallingAssociation>
<DeleteIccpAssociation bind:open={deleteIccpAssociation} existing={editIccpAssociationValue} onsuccess={(id: string) => onDelete(id)}></DeleteIccpAssociation>
