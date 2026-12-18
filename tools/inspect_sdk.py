#!/usr/bin/env python3
"""Inspect user-supplied archives without copying proprietary files into the repository."""
import hashlib, sys, zipfile
for name in sys.argv[1:]:
    with open(name,'rb') as f: digest=hashlib.file_digest(f,'sha256').hexdigest()
    print(name, digest)
    with zipfile.ZipFile(name) as z:
        for entry in z.namelist():
            if entry.endswith(('.h','.cs')):
                text=z.read(entry).decode('utf-8',errors='replace')
                if any(s in text for s in ['HandTracking_ReadData','k_HandDataLength','xr_camera_provider_create']):
                    print('Relevant API source:',entry)
