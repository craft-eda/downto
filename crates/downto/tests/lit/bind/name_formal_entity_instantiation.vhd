-- In a direct entity instantiation the formals denote the entity's
-- generics and ports (LRM 11.7.2). A formal may name an element of a
-- record port, which is deferred, or be wrapped in a type conversion
-- (LRM 6.5.7.1).
-- RUN: downto bind --unit work.top e.vhd | FileCheck %s
-- CHECK: work.top entity e.vhd
-- CHECK-NEXT: work.top(a) architecture e.vhd
-- CHECK-NEXT: 292..295 top -> work.top@entity
-- CHECK-NEXT: 315..318 bit -> std.standard.bit@type
-- CHECK-NEXT: 333..337 real -> std.standard.real@type
-- CHECK-NEXT: 358..362 work -> work@library
-- CHECK-NEXT: 363..366 sub -> work.sub@entity
-- CHECK-NEXT: 367..370 rtl -> work.sub(rtl)@architecture
-- CHECK-NEXT: 389..390 w -> formal work.sub.w@generic
-- CHECK-NEXT: 411..413 pr -> formal work.sub.pr@port
-- CHECK-NEXT: 414..416 lo -> deferred(field)
-- CHECK-NEXT: 420..421 l -> work.top(a).l@signal
-- CHECK-NEXT: 423..425 pr -> formal work.sub.pr@port
-- CHECK-NEXT: 426..428 hi -> deferred(field)
-- CHECK-NEXT: 432..433 h -> work.top(a).h@signal
-- CHECK-NEXT: 435..439 real -> std.standard.real@type
-- CHECK-NEXT: 440..441 y -> formal work.sub.y@port
-- CHECK-NEXT: 446..447 r -> work.top(a).r@signal
-- FILE: e.vhd
package pkg is
  type pair is record
    lo, hi : bit;
  end record;
end package;
use work.pkg.all;
entity sub is
  generic (w : natural := 1);
  port (pr : out pair; y : out integer);
end entity;
architecture rtl of sub is
begin
end architecture;
entity top is
end entity;
architecture a of top is
  signal l, h : bit;
  signal r : real;
begin
  u : entity work.sub(rtl)
    generic map (w => 3)
    port map (pr.lo => l, pr.hi => h, real(y) => r);
end architecture;
