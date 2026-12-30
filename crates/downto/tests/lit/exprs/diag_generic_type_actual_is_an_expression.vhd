-- The actual of a generic type is a subtype indication (LRM 6.5.7.2), whose
-- type mark is a name (LRM 6.3). A type mark in parentheses, a literal, an
-- operation, a range, an allocator and a qualified expression are none, and
-- each is reported once, in the generic map of an instantiated package, of an
-- instantiated subprogram and of a component instance. A name that denotes no
-- type keeps its own message.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:382..387: error[DT0350]: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:436..462: error[DT0350]: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:511..512: error[DT0350]: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:561..566: error[DT0350]: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:615..625: error[DT0350]: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:674..681: error[DT0350]: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:730..739: error[DT0350]: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:788..789: error[DT0350]: the actual of a generic type must denote a type or subtype, and c does not (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:832..837: error[DT0350]: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:875..880: error[DT0350]: the actual of a generic type must be a subtype indication, and this expression is none (LRM 6.5.7.2)
-- CHECK-NOT: error[
-- FILE: t.vhd
package gp is
  generic (type t);
end package;
entity top is
end entity;
architecture a of top is
  component leaf is
    generic (type t);
  end component;
  constant c : integer := 3;
  function f generic (type t) parameter (x : t) return t is
  begin
    return x;
  end function;
  package p0 is new work.gp generic map (t => bit);
  package p1 is new work.gp generic map (t => (bit));
  package p2 is new work.gp generic map (t => ((bit_vector(1 downto 0))));
  package p3 is new work.gp generic map (t => 5);
  package p4 is new work.gp generic map (t => c + 1);
  package p5 is new work.gp generic map (t => 1 downto 0);
  package p6 is new work.gp generic map (t => new bit);
  package p7 is new work.gp generic map (t => bit'('0'));
  package p8 is new work.gp generic map (t => c);
  function g is new f generic map (t => (bit));
begin
  u : leaf generic map (t => (bit));
end architecture;
