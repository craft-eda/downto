package p is
  type T is range 0 to 7;
  type V is array (3 downto 0) of T;
  function mk return V;
  constant d : V := mk;
  constant x : T := d(3);
  constant y : T := d(4);
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 120..122 Call : V@46
-- CHECK: 144..148 Index : T@20
-- CHECK-NEXT: 170..174 Index : T@20
-- CHECK: input.vhd:172..173: error[DT0304]: index outside array range
