-- A method of a protected type is named by a selected name whose prefix is
-- the shared variable (LRM 5.6.2, 8.3); the method depends on the variable's
-- type and is deferred.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 414..418 work -> work@library
-- CHECK-NEXT: 419..422 pkg -> work.pkg@package
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 470..471 e -> work.e@entity
-- CHECK-NEXT: 498..505 counter -> work.pkg.counter@type
-- CHECK-NEXT: 543..550 integer -> std.standard.integer@type
-- CHECK-NEXT: 564..566 sv -> work.e(a).sv@variable
-- CHECK-NEXT: 567..570 inc -> deferred(field)
-- CHECK-NEXT: 576..577 x -> work.e(a).process#1.x@variable
-- CHECK-NEXT: 581..583 sv -> work.e(a).sv@variable
-- CHECK-NEXT: 584..587 get -> deferred(field)
-- FILE: e.vhd
package pkg is
  type counter is protected
    procedure inc;
    impure function get return integer;
  end protected;
end package;
package body pkg is
  type counter is protected body
    variable n : integer := 0;
    procedure inc is
    begin
      n := n + 1;
    end procedure;
    impure function get return integer is
    begin
      return n;
    end function;
  end protected body;
end package body;
use work.pkg.all;
entity e is
end entity;
architecture a of e is
  shared variable sv : counter;
begin
  process is
    variable x : integer;
  begin
    sv.inc;
    x := sv.get;
    wait;
  end process;
end architecture;
