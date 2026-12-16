<script lang="ts">
	import { ApplicationContext, getApplicationContext } from '#lib/contexts/ApplicationContext';
	import type { AcseListenerReport, CreateIccpAssociationRequest, IccpAssociation, IccpAssociationReport } from '#lib/services/ScadaForgeRequestService';
	import { name } from 'eslint-plugin-svelte/lib/meta';
	import { Button, Checkbox, Heading, Input, Label, Modal, Select } from 'flowbite-svelte';
	import { onMount } from 'svelte';

	const createBlankEntry = () => {
		return {
			associationId: '',
			associationName: '',
			associationEnabled: true,
			associationVersion: '2000.08',
			associationListenerId: '',
			associationListenerName: '',
			associationLocalDomain: '',
			associationRemoteDomain: '',
			associationLocalTable: '',
			associationRemoteTable: '',
			associationLocalApTitle: '',
			associationRemoteApTitle: '',
			associationLocalAeQualifier: '',
			associationRemoteAeQualifier: '',
			associationLocalTsap: '',
			associationRemoteTsap: '',
			associationLocalSsap: '',
			associationRemoteSsap: '',
			associationLocalPsap: '',
			associationRemotePsap: ''
		};
	};
	async function createOrUpdate(context: ApplicationContext, value: IccpAssociation | CreateIccpAssociationRequest) {
		console.log(value);
		if ('id' in value) {
			return await context.getScadaForgeRequestService().updateIccpAssociation(value);
		} else {
			return await context.getScadaForgeRequestService().createIccpAssociation(value);
		}
	}

	let context = getApplicationContext();
	let association = $state(createBlankEntry());
	let { open = $bindable(false), existing = undefined, onsuccess = (value: IccpAssociationReport) => {} }: { open: boolean; existing?: undefined | IccpAssociationReport; onsuccess: (value: IccpAssociationReport) => void } = $props();

	let acseAssociations = $state<Array<AcseListenerReport>>([]);

	onMount(async () => {
		try {
			acseAssociations = await context.getScadaForgeRequestService().fetchAcseListeners();
		} catch (e) {
			console.log(e);
		}
	});

	$effect(() => {
		open; // Update using existing value when the dialog is open.
		if (!!existing && 'called' in existing.source) {
			association = {
				associationId: existing.id,
				associationName: existing.name,
				associationEnabled: existing.enabled,
				associationVersion: existing.version,
				associationListenerId: existing.source.called.listenerId,
				associationListenerName: existing.source.called.listenerName,
				associationLocalDomain: existing.localDomain,
				associationRemoteDomain: existing.remoteDomain,
				associationLocalTable: existing.localBilateralTableId,
				associationRemoteTable: existing.remoteBilateralTableId,
				associationLocalApTitle: existing.localDataCenterParameters.aeTitle.apTitle,
				associationRemoteApTitle: existing.remoteDataCenterParameters.aeTitle.apTitle,
				associationLocalAeQualifier: existing.localDataCenterParameters.aeTitle.aeQualifier.toString(),
				associationRemoteAeQualifier: existing.remoteDataCenterParameters.aeTitle.aeQualifier.toString(),
				associationLocalTsap: existing.localDataCenterParameters.tsapId || '',
				associationRemoteTsap: existing.remoteDataCenterParameters.tsapId || '',
				associationLocalSsap: existing.localDataCenterParameters.sessionSelector || '',
				associationRemoteSsap: existing.remoteDataCenterParameters.sessionSelector || '',
				associationLocalPsap: existing.localDataCenterParameters.presentationSelector || '',
				associationRemotePsap: existing.remoteDataCenterParameters.presentationSelector || ''
			};
		}
	});
	let submitButtonLabel = $derived(!!association.associationId ? 'Update' : 'Create');
</script>

<Modal title="New TASE.2 Calling Association" form class="border" {open} outsideclose={false} onclose={() => (open = false)}>
	<div class="mb-6 grid gap-6 md:grid-cols-2">
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Name</Label>
			<Input type="text" bind:value={association.associationName} placeholder="New Association" maxlength={64} pattern="^[a-zA-Z0-9_ \-]+$" required />
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Enabled</Label>
			<Select
				class="mt-2"
				items={[
					{ value: true, name: 'Yes' },
					{ value: false, name: 'No' }
				]}
				bind:value={association.associationEnabled}
			/>
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Version</Label>
			<Select
				class="mt-2"
				items={[
					{ value: '1996.08', name: '1996.08' },
					{ value: '2000.08', name: '2000.08' }
				]}
				bind:value={association.associationVersion}
			/>
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Authentication</Label>
			<Input type="text" value="None" disabled />
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">ACSE Listener</Label>
			<Select
				class="mt-2"
				items={acseAssociations.map((acseAssociation) => {
					return { value: acseAssociation.id, name: acseAssociation.name };
				})}
				bind:value={association.associationListenerId}
				placeholder="ACSE Listener"
				clearable
			/>
		</div>
		<div></div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Local Domain</Label>
			<Input type="text" bind:value={association.associationLocalDomain} placeholder="MY_DOMAIN" maxlength={32} pattern="^[a-zA-Z0-9_]$" required></Input>
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Remote Domain</Label>
			<Input type="text" bind:value={association.associationRemoteDomain} placeholder="YOUR_DOMAIN" maxlength={32} pattern="^[a-zA-Z0-9_]$" required></Input>
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Local Table</Label>
			<Input type="text" bind:value={association.associationLocalTable} placeholder="MY_TABLE_ID" maxlength={32} pattern="^[a-zA-Z0-9_]$" required></Input>
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Remote Table</Label>
			<Input type="text" bind:value={association.associationRemoteTable} placeholder="YOUR_TABLE_ID" maxlength={32} pattern="^[a-zA-Z0-9_]$" required></Input>
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Local AP Title</Label>
			<Input type="text" bind:value={association.associationLocalApTitle} placeholder="1.2.3.4" maxlength={256} pattern="([0-9]+)(\.([0-9]+))*" required></Input>
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Remote AP Title</Label>
			<Input type="text" bind:value={association.associationRemoteApTitle} placeholder="1.2.3.4" maxlength={256} pattern="([0-9]+)(\.([0-9]+))*" required></Input>
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Local AE Qualifier</Label>
			<Input type="text" bind:value={association.associationLocalAeQualifier} placeholder="Integer: 1234" maxlength={32} pattern="[0-9]+" required />
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Remote AE Qualifier</Label>
			<Input type="text" bind:value={association.associationRemoteAeQualifier} placeholder="Integer: 1234" maxlength={32} pattern="[0-9]+" required />
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Local TSAP</Label>
			<Input type="text" bind:value={association.associationLocalTsap} placeholder="Hexadecimal Bytes: 0015ABCD" maxlength={32} pattern="([0-9a-zA-Z][0-9a-zA-Z])+" />
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Remote TSAP</Label>
			<Input type="text" bind:value={association.associationRemoteTsap} placeholder="Hexadecimal Bytes: 0015ABCD" maxlength={32} pattern="([0-9a-zA-Z][0-9a-zA-Z])+" />
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Local SSAP</Label>
			<Input type="text" bind:value={association.associationLocalSsap} placeholder="Hexadecimal Bytes: 0015ABCD" maxlength={32} pattern="([0-9a-zA-Z][0-9a-zA-Z])+" />
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Remote SSAP</Label>
			<Input type="text" bind:value={association.associationRemoteSsap} placeholder="Hexadecimal Bytes: 0015ABCD" maxlength={32} pattern="([0-9a-zA-Z][0-9a-zA-Z])+" />
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Local PSAP</Label>
			<Input type="text" bind:value={association.associationLocalPsap} placeholder="Hexadecimal Bytes: 0015ABCD" maxlength={32} pattern="([0-9a-zA-Z][0-9a-zA-Z])+" />
		</div>
		<div>
			<Label class="text-heading mb-2.5 block text-sm font-medium">Remote PSAP</Label>
			<Input type="text" bind:value={association.associationRemotePsap} placeholder="Hexadecimal Bytes: 0015ABCD" maxlength={32} pattern="([0-9a-zA-Z][0-9a-zA-Z])+" />
		</div>
	</div>

	{#snippet footer()}
		<Button
			type="submit"
			color="blue"
			onclick={async () => {
				let updatedAssociation: IccpAssociation | CreateIccpAssociationRequest = {
					name: association.associationName,
					enabled: true,
					version: '2000.08',
					localDomain: association.associationLocalDomain,
					remoteDomain: association.associationRemoteDomain,
					localBilateralTableId: association.associationLocalTable,
					remoteBilateralTableId: association.associationRemoteTable,
					source: {
						called: {
							listenerId: association.associationListenerId
						}
					},
					localDataCenterParameters: {
						aeTitle: {
							apTitle: association.associationLocalApTitle,
							aeQualifier: BigInt(association.associationLocalAeQualifier)
						},
						tsapId: association.associationLocalTsap,
						sessionSelector: association.associationLocalSsap,
						presentationSelector: association.associationLocalPsap
					},
					remoteDataCenterParameters: {
						aeTitle: {
							apTitle: association.associationRemoteApTitle,
							aeQualifier: BigInt(association.associationRemoteAeQualifier)
						},
						tsapId: association.associationRemoteTsap,
						sessionSelector: association.associationRemoteSsap,
						presentationSelector: association.associationRemotePsap
					}
				};
				if (!!association.associationId) {
					updatedAssociation = { id: association.associationId, ...updatedAssociation };
				}
				let value = await createOrUpdate(context, updatedAssociation);
				association = createBlankEntry();
				onsuccess(value);
				open = false;
			}}>{submitButtonLabel}</Button
		>
		<Button
			color="alternative"
			onclick={() => {
				association = createBlankEntry();
				open = false;
			}}>Cancel</Button
		>
	{/snippet}
</Modal>
