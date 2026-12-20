-- The uninstantiated package must exist.
-- RUN: not downto units inst.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package instance of work.absent
-- CHECK: inst.vhd:22..28: error[DT0202]: no design unit work.absent
-- FILE: inst.vhd
package p is new work.absent;
