-- The designated subtype of an access type may name a type before its full
-- declaration only without a constraint or a resolution indication (LRM
-- 5.4.2): a resolution function there is DT0306, reported once, and the
-- plain designated subtype is accepted.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:91..92: error[DT0306]: type a is incomplete here: as the designated subtype of an access type it takes no constraint or resolution before its full declaration
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  function res (v : bit_vector) return bit;
  type a;
  type ra is access res a;
  type pa is access a;
  type a is ('0', '1');
end;
