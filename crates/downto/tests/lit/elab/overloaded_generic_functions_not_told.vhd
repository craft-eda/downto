-- An actual that conforms to more than one generic function of a designator
-- leaves it open which it is for, and what they denote unknown. That is no
-- error where every generic can have its own actual or its default (LRM
-- 6.5.6.2, 6.5.7.2); an association with open gives none, so c6 is
-- -3 + 3 * 4.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: generic n : integer = 9
-- CHECK-NOT: DT
-- FILE: t.vhd
package two is
  generic (function g(l : integer) return integer;
           function g(l, r : integer) return integer);
end package;
package box is
  generic (function g(l : integer) return integer is <>;
           function g(l, r : integer) return integer is <>);
end package;
package one is
  generic (function g(l : integer) return integer is <>;
           function g(l, r : integer) return integer);
end package;
package fs is
  function o(l : integer) return integer;
  function o(l, r : integer) return integer;
  function u(l : integer) return integer;
end package;
package body fs is
  function o(l : integer) return integer is begin return l; end;
  function o(l, r : integer) return integer is begin return l + r; end;
  function u(l : integer) return integer is begin return l; end;
end package body;
entity etwo is
  generic (function g(l : integer) return integer;
           function g(l, r : integer) return integer);
end entity;
architecture x of etwo is begin end architecture;
package dflt is
  generic (function g(l : integer) return integer is <>;
           function g(l, r : integer) return integer is <>);
  constant c : integer := g(3) + g(3, 4);
end package;
entity edflt is
  generic (function g(l : integer) return integer is <>;
           function g(l, r : integer) return integer is <>);
end entity;
architecture x of edflt is begin end architecture;
entity show is generic (n : integer); end entity;
architecture x of show is begin end architecture;
entity top is end entity;
architecture rtl of top is
  function g(l : integer) return integer is begin return -l; end;
  function g(l, r : integer) return integer is begin return l * r; end;
  package k1 is new work.two generic map (g => work.fs.o, g => work.fs.o);
  package k2 is new work.one generic map (g => work.fs.o);
  package k3 is new work.two generic map (g => work.fs.o, g => work.fs.u);
  package k4 is new work.box generic map (g => work.fs.u, g => work.fs.o);
  package k5 is new work.dflt generic map (g => work.fs.o);
  package k6 is new work.dflt generic map (g => open, g => open);
  package k7 is new work.dflt generic map (g => open, g => work.fs.o);
  constant c6 : integer := k6.c;
begin
  l1 : entity work.etwo generic map (g => work.fs.o, g => work.fs.o);
  l2 : entity work.edflt generic map (g => work.fs.o);
  v6 : entity work.show generic map (c6);
  l3 : entity work.edflt generic map (g => open, g => open);
end architecture;
