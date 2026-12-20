-- A formal designator shall name a formal of the instantiated component or
-- entity (LRM 6.5.7.1, 11.7.2); b and c are neither.
-- RUN: not downto bind --unit work.top e.vhd 2>&1 | FileCheck %s
-- CHECK: work.top entity e.vhd
-- CHECK-NEXT: work.top(a) architecture e.vhd
-- CHECK-NEXT: 149..152 top -> work.top@entity
-- CHECK-NEXT: 192..195 bit -> std.standard.bit@type
-- CHECK-NEXT: 199..202 '0' -> overloaded(2)
-- CHECK-NEXT: 235..238 bit -> std.standard.bit@type
-- CHECK-NEXT: 253..256 sub -> work.top(a).sub@component
-- CHECK-NEXT: 267..268 b -> unresolved
-- CHECK-NEXT: 272..273 x -> work.top(a).x@signal
-- CHECK-NEXT: 290..294 work -> work@library
-- CHECK-NEXT: 295..298 sub -> work.sub@entity
-- CHECK-NEXT: 309..310 c -> unresolved
-- CHECK-NEXT: 314..315 x -> work.top(a).x@signal
-- CHECK-NEXT: e.vhd:267..268: error[DT0219]: b is not a formal of component sub
-- CHECK-NEXT: e.vhd:309..310: error[DT0219]: c is not a formal of entity work.sub
-- CHECK-NOT: error
-- FILE: e.vhd
entity sub is
  port (a : in bit := '0');
end entity;
architecture rtl of sub is
begin
end architecture;
entity top is
end entity;
architecture a of top is
  component sub is
    port (a : in bit := '0');
  end component;
  signal x : bit;
begin
  u0 : sub port map (b => x);
  u1 : entity work.sub port map (c => x);
end architecture;
