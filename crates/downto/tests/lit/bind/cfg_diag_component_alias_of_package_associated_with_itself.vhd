-- A generic package associated with itself in the generic map of its header,
-- directly or through another, denotes nothing (LRM 6.5.5, 6.5.7.2), which
-- is reported there. Each package keeps its own component then, so a
-- configuration specification through an alias of it still ends (LRM 7.3.1).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:178..180: error[DT0224]: generic ip is associated with ip itself, so it denotes nothing (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:364..366: error[DT0224]: generic ip is associated with ip itself, through other generics of this map, so it denotes nothing (LRM 6.5.7.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (k : integer);
  component bar is end component;
end package;
package one is
  generic (package ip is new work.gp generic map (<>));
  generic map (ip => ip);
  alias n is ip.bar;
end package;
package two is
  generic (package ip is new work.gp generic map (<>);
           package iq is new work.gp generic map (<>));
  generic map (ip => iq, iq => ip);
  alias n is ip.bar;
end package;
entity top is end entity;
architecture a of top is
  for all : work.one.n use open;
  for all : work.two.n use open;
begin
  u1 : work.one.n;
  u2 : work.two.n;
end architecture;
