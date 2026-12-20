-- Identifiers fold to lower case; extended identifiers keep their case.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant abc : (subtype integer) := xyz
-- CHECK-NEXT: 1 constant \Ext\ : (subtype integer) := \Ext\
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package P is
  constant ABC : INTEGER := Xyz;
  constant \Ext\ : integer := \Ext\;
end;
