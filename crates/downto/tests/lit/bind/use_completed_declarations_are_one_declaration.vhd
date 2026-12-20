-- An incomplete type declaration and its full declaration declare one type
-- (LRM 5.4.2), identified by the full declaration: the package exports it
-- once, so a use clause or an expanded name denotes it without ambiguity, and
-- names of the type before its full declaration denote it too. A deferred
-- constant and its full declaration declare one constant (LRM 4.8), identified
-- by the deferred declaration, which uses in the package body also denote; a
-- subprogram body and a protected type body complete their declarations.
-- NVC 1.23.1 and GHDL 6.1.0 accept this design.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.inc entity e.vhd
-- CHECK-NEXT: 642..646 work -> work@library
-- CHECK-NEXT: 647..649 lt -> work.lt@package
-- CHECK-NEXT: work.inc(a) architecture e.vhd
-- CHECK-NEXT: 692..695 inc -> work.inc@entity
-- CHECK-NEXT: 723..730 counter -> work.lt.counter@type
-- CHECK-NEXT: 765..774 entry_ptr -> work.lt.entry_ptr@type
-- CHECK-NEXT: 793..797 work -> work@library
-- CHECK-NEXT: 798..800 lt -> work.lt@package
-- CHECK-NEXT: 801..806 entry -> work.lt.entry@type
-- CHECK-NEXT: 825..832 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 836..837 k -> work.lt.k@constant
-- CHECK-NEXT: 840..841 f -> work.lt.f@function
-- CHECK-NEXT: 847..851 work -> work@library
-- CHECK-NEXT: 852..854 lt -> work.lt@package
-- CHECK-NEXT: 855..856 k -> work.lt.k@constant
-- CHECK-NEXT: 870..871 n -> work.inc(a).process#1.n@variable
-- CHECK-NEXT: 879..884 entry -> work.lt.entry@type
-- CHECK-NEXT: 886..887 v -> deferred(choice)
-- CHECK-NEXT: 894..899 older -> deferred(choice)
-- CHECK-NEXT: work.lt package e.vhd
-- CHECK-NEXT: 55..60 entry -> work.lt.entry@type
-- CHECK-NEXT: 97..104 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 118..127 entry_ptr -> work.lt.entry_ptr@type
-- CHECK-NEXT: 158..165 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 249..256 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 265..272 natural -> std.standard.natural@subtype
-- CHECK-NEXT: work.lt package body e.vhd
-- CHECK-NEXT: 321..328 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 385..392 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 396..397 k -> work.lt.k@constant
-- CHECK-NEXT: 426..427 n -> work.lt(body).counter.n@variable
-- CHECK-NEXT: 431..432 n -> work.lt(body).counter.n@variable
-- CHECK-NEXT: 493..500 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 509..516 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 537..542 entry -> work.lt.entry@type
-- CHECK-NEXT: 561..568 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 572..573 k -> work.lt.k@constant
-- CHECK-NEXT: 594..595 f -> work.lt.f@function
-- CHECK-NEXT: 596..597 x -> work.lt(body).f.x@parameter
-- CHECK-NEXT: 601..602 c -> work.lt(body).f.c@variable
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package lt is
  type entry;
  type entry_ptr is access entry;
  type entry is record
    v     : natural;
    older : entry_ptr;
  end record;
  constant k : natural;
  type counter is protected
    procedure inc;
  end protected;
  function f (x : natural) return natural;
end package;
package body lt is
  constant k : natural := 3;
  type counter is protected body
    variable n : natural := k;
    procedure inc is begin n := n + 1; end procedure;
  end protected body;
  function f (x : natural) return natural is
    variable e : entry;
    variable c : natural := k;
  begin
    return f(x) + c;
  end function;
end package body;
use work.lt.all;
entity inc is end;
architecture a of inc is
  shared variable cnt : counter;
begin
  process
    variable n : entry_ptr;
    variable m : work.lt.entry;
    variable i : natural := k + f(1) + work.lt.k;
  begin
    n := new entry'(v => 1, older => null);
    wait;
  end process;
end;
