-- A choice of an array aggregate that homographs of two use clauses hide is
-- reported as any other name is (LRM 12.4). One that only a failed use
-- clause could declare is not reported again, and a choice that is no
-- element of a record is reported as that alone (LRM 9.3.3.2).
-- RUN: not downto types p.vhd 2>&1 | FileCheck %s
-- CHECK: p.vhd:219..220: error[DT0207]: k is ambiguous: use clauses make constant work.p.k and constant work.q.k visible, which hide each other
-- CHECK: p.vhd:265..269: error[DT0214]: gone is not declared in package work.p
-- CHECK: p.vhd:448..452: error[DT0316]: record type rec has no element named nope
-- CHECK-NOT: error
-- FILE: p.vhd
package p is
  constant k : integer := 0;
end package;
package q is
  constant k : integer := 1;
end package;
use work.p.all;
use work.q.all;
package r is
  type arr is array (0 to 3) of integer;
  constant c : arr := (k => 1, others => 0);
end package;
use work.p.gone;
package s is
  type arr is array (0 to 3) of integer;
  type rec is record
    x : integer;
  end record;
  constant c : arr := (gone => 1, others => 0);
  constant d : rec := (nope => 1);
end package;
