-- Completions within one declarative part: a protected type body, a
-- subprogram body after its specification and a full type declaration after
-- its incomplete declaration each complete one declaration rather than adding
-- a homograph, so their names carry no homograph index. NVC 1.23.1 and
-- GHDL 6.1.0 accept this design.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.ar entity e.vhd
-- CHECK-NEXT: work.ar(a) architecture e.vhd
-- CHECK-NEXT: 582..584 ar -> work.ar@entity
-- CHECK-NEXT: 623..627 node -> work.ar(a).node@type
-- CHECK-NEXT: 663..667 link -> work.ar(a).link@type
-- CHECK-NEXT: 699..706 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 715..722 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 742..749 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 758..765 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 782..783 x -> work.ar(a).g.x@parameter
-- CHECK-NEXT: 814..821 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 825..826 g -> work.ar(a).g@function
-- CHECK-NEXT: 864..868 link -> work.ar(a).link@type
-- CHECK-NEXT: 887..891 node -> work.ar(a).node@type
-- CHECK-NEXT: 905..906 l -> work.ar(a).process#1.l@variable
-- CHECK-NEXT: 914..918 node -> work.ar(a).node@type
-- CHECK-NEXT: work.pp package e.vhd
-- CHECK-NEXT: 92..99 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 157..164 counter -> work.pp.counter@type
-- CHECK-NEXT: work.pp package body e.vhd
-- CHECK-NEXT: 249..256 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 290..291 n -> work.pp(body).counter.n@variable
-- CHECK-NEXT: 295..296 n -> work.pp(body).counter.n@variable
-- CHECK-NEXT: 348..355 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 372..373 n -> work.pp(body).counter.n@variable
-- CHECK-NEXT: 450..457 counter -> work.pp.counter@type
-- CHECK-NEXT: 483..490 counter -> work.pp.counter@type
-- CHECK-NEXT: 504..505 c -> work.pp(body).use_it.c@parameter
-- CHECK-NEXT: 506..509 inc -> deferred(field)
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package pp is
  type counter is protected
    procedure inc;
    impure function get return natural;
  end protected;
  procedure use_it (variable c : inout counter);
end package;
package body pp is
  type counter is protected body
    variable n : natural := 0;
    procedure inc is begin n := n + 1; end procedure;
    impure function get return natural is begin return n; end function;
  end protected body;
  procedure use_it (variable c : inout counter) is
    variable local : counter;
  begin
    c.inc;
  end procedure;
end package body;
entity ar is end;
architecture a of ar is
  type node;
  type link is access node;
  type node is record next_node : link; end record;
  function g (x : natural) return natural;
  function g (x : natural) return natural is begin return x; end function;
  constant c : natural := g(1);
begin
  process
    variable l : link;
    variable n : node;
  begin
    l := new node;
    wait;
  end process;
end;
