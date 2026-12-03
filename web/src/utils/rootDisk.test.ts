// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

import { describe, expect, it } from 'vitest'
import { isContainerDiskImage, rootDisk } from './rootDisk'

describe('rootDisk', () => {
  it('keeps the chosen containerdisk image when extra disks are listed', () => {
    expect(rootDisk('quay.io/containerdisks/ubuntu:24.04', 20).source).toEqual({
      type: 'containerDisk',
      image: 'quay.io/containerdisks/ubuntu:24.04',
    })
  })

  it('maps existing volumes and blank disks like the server does', () => {
    expect(rootDisk('pvc:data', 10).source).toEqual({ type: 'pvc', name: 'data' })
    expect(rootDisk('datavolume:golden', 10).source).toEqual({ type: 'dataVolume', name: 'golden' })
    expect(rootDisk('blank:40Gi', 20)).toMatchObject({ size: '40Gi', source: { type: 'blank' } })
    expect(rootDisk('', 20)).toMatchObject({ size: '20Gi', source: { type: 'blank' } })
  })

  it('knows which references are containerdisks', () => {
    expect(isContainerDiskImage('quay.io/containerdisks/fedora:44')).toBe(true)
    expect(isContainerDiskImage('blank:20Gi')).toBe(false)
    expect(isContainerDiskImage('datavolume:golden')).toBe(false)
  })
})
