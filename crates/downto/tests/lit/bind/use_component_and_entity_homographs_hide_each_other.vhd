-- An entity made potentially visible by `use work.all` and a component of the
-- same name made potentially visible by a package's use clause are
-- homographs, so neither is directly visible (LRM 12.4 c): a component
-- instantiation naming them is an error. GHDL 6.1.0 agrees; NVC 1.23.1
-- accepts it. An entity aspect names the entity directly.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.comps package e.vhd
-- CHECK-NEXT: 139..142 bit -> std.standard.bit@type
-- CHECK-NEXT: work.leaf entity e.vhd
-- CHECK-NEXT: 30..33 bit -> std.standard.bit@type
-- CHECK-NEXT: work.leaf(a) architecture e.vhd
-- CHECK-NEXT: 66..70 leaf -> work.leaf@entity
-- CHECK-NEXT: work.top entity e.vhd
-- CHECK-NEXT: 179..183 work -> work@library
-- CHECK-NEXT: 193..197 work -> work@library
-- CHECK-NEXT: 198..203 comps -> work.comps@package
-- CHECK-NEXT: work.top(a) architecture e.vhd
-- CHECK-NEXT: 246..249 top -> work.top@entity
-- CHECK-NEXT: 266..269 bit -> std.standard.bit@type
-- CHECK-NEXT: 284..288 leaf -> unresolved
-- CHECK-NEXT: 299..300 i -> unresolved
-- CHECK-NEXT: 304..305 s -> work.top(a).s@signal
-- CHECK-NEXT: 325..329 leaf -> unresolved
-- CHECK-NEXT: 340..341 i -> unresolved
-- CHECK-NEXT: 345..346 s -> work.top(a).s@signal
-- CHECK-NEXT: 363..367 work -> work@library
-- CHECK-NEXT: 368..372 leaf -> work.leaf@entity
-- CHECK-NEXT: 383..384 i -> formal work.leaf.i@port
-- CHECK-NEXT: 388..389 s -> work.top(a).s@signal
-- CHECK-NOT: error
-- CHECK: e.vhd:284..288: error[DT0207]: leaf is ambiguous: use clauses make component work.comps.leaf and entity work.leaf visible, which hide each other
-- CHECK: e.vhd:325..329: error[DT0207]: leaf is ambiguous: use clauses make component work.comps.leaf and entity work.leaf visible, which hide each other
-- CHECK-NOT: error
-- FILE: e.vhd
entity leaf is
  port (i : in bit);
end entity;
architecture a of leaf is begin end;
package comps is
  component leaf is
    port (i : in bit);
  end component;
end package;
use work.all;
use work.comps.all;
entity top is end;
architecture a of top is
  signal s : bit;
begin
  u1 : leaf port map (i => s);
  u2 : component leaf port map (i => s);
  u3 : entity work.leaf port map (i => s);
end;
