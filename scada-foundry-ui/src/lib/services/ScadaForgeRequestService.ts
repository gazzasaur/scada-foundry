import type { IccpAssociationStateMessage } from './ScadaForgeStreamService';

export type AssociationType = 'clientUnidirectional' | 'clientBidirectional' | 'serverUnidirectional' | 'serverBidirectional';

export interface AcseAeTitle {
	apTitle: string;
	aeQualifier: BigInt;
}

export interface AcseIdentityParameters {
	tsapId?: string;
	sessionSelector?: string;
	presentationSelector?: string;
	aeTitle: AcseAeTitle;
}

export interface IccpAssociationListener {
	id: string;
	name: string;
}

export interface IccpAssociationSource {
	called?: {
		listener?: IccpAssociationListener;
	};
	calling?: {
		host: string;
		port: number;
	};
}

export interface AcseListener {
	id: string;
	name: string;
	host: string;
	port: number;
}

export interface AcseListenerRegistration {}

export interface AcseListenerReport {
	id: string;
	name: string;
	host: string;
	port: number;
	status: string;

	registrations: Array<AcseListenerRegistration>;
}

export interface CalledIccpAssociationConfigurationSource {
	listenerId: string;
}

export interface CallingIccpAssociationConfigurationSource {
	host: string;
	port: number;
}

export type IccpAssociationConfigurationSource = { called: CalledIccpAssociationConfigurationSource } | { calling: CallingIccpAssociationConfigurationSource };

export interface CalledIccpAssociationOperationalSource {
	listenerId: string;
	listenerName: string;
}

export interface EntitiyIdentifier {
	id: string;
	name: string;
}

export interface CallingIccpAssociationOperationalSource {
	host: string;
	port: number;
}

export type IccpDatasetOperationalSource = { client: EntitiyIdentifier } | { server: EntitiyIdentifier };
export type IccpAssociationOperationalSource = { called: CalledIccpAssociationOperationalSource } | { calling: CallingIccpAssociationOperationalSource };

export interface CreateIccpAssociationRequest {
	name: string;
	enabled: boolean;
	version: string;
	localDomain: string;
	remoteDomain: string;
	localBilateralTableId: string;
	remoteBilateralTableId: string;
	source: IccpAssociationConfigurationSource;
	localDataCenterParameters: AcseIdentityParameters;
	remoteDataCenterParameters: AcseIdentityParameters;
}

export interface IccpAssociation {
	id: string;
	name: string;
	version: string;
	enabled: boolean;

	localDomain: string;
	remoteDomain: string;
	localBilateralTableId: string;
	remoteBilateralTableId: string;

	source: IccpAssociationSource;

	localDataCenterParameters: AcseIdentityParameters;
	remoteDataCenterParameters: AcseIdentityParameters;
}
export interface IccpAssociationReport {
	id: string;
	name: string;
	version: string;
	enabled: boolean;

	localDomain: string;
	remoteDomain: string;
	localBilateralTableId: string;
	remoteBilateralTableId: string;

	source: IccpAssociationOperationalSource;

	localDataCenterParameters: AcseIdentityParameters;
	remoteDataCenterParameters: AcseIdentityParameters;

	status: OperationalStatus;
}

export interface IccpDatasetOperationalReport {
	id: string;
	name: string;
	association: string;
	source: "client" | "server";

    enabled: boolean;

    interval?: number;
    integrity?: number;
    report_by_exception: boolean;
    report_on_object_change: boolean;

	status: OperationalStatus;
}

export interface OperationalStatus {
	name: string,
	reason: String,
}

export interface IccpDataPoint {
	associationId: string;
	dataPointName: string;
	dataPointDomain: string; // Can be blank
	dataPointType: 'State' | 'RealQ' | 'DiscreteQ'; // Can be blank
}

export class ScadaForgeRequestService {
	constructor(private url: string) {}

	public async fetchAcseListeners(): Promise<Array<AcseListenerReport>> {
		return this.fromJson(await (await fetch(`${this.url}/fetchacselisteners`)).text()) as Array<AcseListenerReport>;
	}

	public async createAcseListener(name: string, host: string, port: number): Promise<AcseListenerReport> {
		return (await this.postWithResult(`${this.url}/createacselistener`, { name, host, port })) as AcseListenerReport;
	}

	public async updateAcseListener(listener: AcseListener): Promise<AcseListenerReport> {
		return (await this.postWithResult(`${this.url}/updateacselistener`, listener)) as AcseListenerReport;
	}

	public async deleteAcseListener(id: string): Promise<void> {
		return await this.postWithoutResult(`${this.url}/deleteacselistener`, { id: id });
	}

	public async fetchIccpAssociations(): Promise<Array<IccpAssociationReport>> {
		return this.fromJson(await (await fetch(`${this.url}/fetchiccpassociations`)).text()) as Array<IccpAssociationReport>;
	}

	public async createIccpAssociation(association: CreateIccpAssociationRequest): Promise<IccpAssociationReport> {
		return (await this.postWithResult(`${this.url}/createiccpassociation`, association)) as IccpAssociationReport;
	}

	public async updateIccpAssociation(association: IccpAssociation): Promise<IccpAssociationReport> {
		return (await this.postWithResult(`${this.url}/updateiccpassociation`, association)) as IccpAssociationReport;
	}

	public async deleteIccpAssociation(id: string): Promise<void> {
		return await this.postWithoutResult(`${this.url}/deleteiccpassociation`, { id: id });
	}

	public async fetchIccpDatasets(): Promise<Array<IccpDatasetOperationalReport>> {
		return this.fromJson(await (await fetch(`${this.url}/fetchiccpdatasets`)).text()) as Array<IccpDatasetOperationalReport>;
	}

	public async createIccpDataPoint(dataPoint: IccpDataPoint): Promise<void> {
		await fetch(`${this.url}/createiccpdatapoint`, {
			method: 'POST',
			headers: { 'Content-type': 'application/json' },
			body: this.toJson(dataPoint)
		});
		return;
	}

	private async postWithReturnId(url: string, data: any): Promise<string> {
		return await (
			await fetch(url, {
				method: 'POST',
				headers: { 'Content-type': 'application/json' },
				body: this.toJson(data)
			})
		).text();
	}

	private async postWithoutResult(url: string, data: any): Promise<void> {
		await fetch(url, {
			method: 'POST',
			headers: { 'Content-type': 'application/json' },
			body: this.toJson(data)
		});
	}

	private async postWithResult(url: string, data: any): Promise<any> {
		return this.fromJson(
			await (
				await fetch(url, {
					method: 'POST',
					headers: { 'Content-type': 'application/json' },
					body: this.toJson(data)
				})
			).text()
		);
	}

	private toJson(data: any): string {
		return JSON.stringify(data, (key: string, value: any) => {
			if (key === 'aeQualifier') {
				// @ts-expect-error TS does not seem to have the context
				return JSON.rawJSON(value.toString());
			}
			return value;
		});
	}

	private fromJson(data: string): any {
		// @ts-expect-error TS does not seem to have the context
		return JSON.parse(data, (key: string, value: any, context: any) => {
			if (key === 'aeQualifier') {
				return BigInt(context.source);
			}
			return value;
		});
	}
}
