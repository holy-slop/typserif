import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { driveLocationUrl, driveUrl, readDriveLocation } from './folder-location';

const read = (path: string) => readDriveLocation(new URL(path, 'http://localhost'));

describe('drive location', () => {
    test('links to the folder and owner of an item', () => {
        assert.equal(driveUrl({ folder_id: 'f1', owner_id: 'u1' }), '/drive?folder=f1&owner=u1');
        assert.equal(driveUrl({ folder_id: null, owner_id: 'u1' }), '/drive?owner=u1');
        assert.equal(driveUrl(null), '/drive');
    });

    test('reads back what it writes', () => {
        for (const path of ['/drive', '/drive?view=shared', '/drive?view=recent', '/drive?folder=f1&owner=u1']) {
            assert.equal(driveLocationUrl(read(path)), path);
        }
    });

    test('treats an unknown view as the drive', () => {
        assert.equal(read('/drive?view=other').view, 'drive');
    });
});
