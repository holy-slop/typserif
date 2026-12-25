export interface UploadRequest {
    url: string;
    body: FormData | string;
    headers: Record<string, string>;
    onProgress: (fraction: number) => void;
}

const TOO_LARGE_STATUS = 413;

function failureMessage(request: XMLHttpRequest): string {
    if (request.status === TOO_LARGE_STATUS) return 'The file is too large.';
    const isWebPage = request.getResponseHeader('Content-Type')?.startsWith('text/html');
    return (!isWebPage && request.responseText) || 'Upload failed.';
}

export function sendUpload({ url, body, headers, onProgress }: UploadRequest): Promise<string> {
    return new Promise((resolve, reject) => {
        const request = new XMLHttpRequest();
        request.open('POST', url);
        for (const [name, value] of Object.entries(headers)) request.setRequestHeader(name, value);
        request.upload.onprogress = (event) => {
            if (event.lengthComputable && event.total > 0) onProgress(event.loaded / event.total);
        };
        request.upload.onload = () => onProgress(1);
        request.onload = () => {
            if (request.status >= 200 && request.status < 300) resolve(request.responseText);
            else reject(new Error(failureMessage(request)));
        };
        request.onerror = () => reject(new Error('The connection was lost.'));
        request.onabort = () => reject(new Error('The upload was stopped.'));
        request.send(body);
    });
}
