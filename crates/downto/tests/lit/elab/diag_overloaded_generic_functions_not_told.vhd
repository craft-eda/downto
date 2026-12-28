-- An actual that conforms to more than one generic function of a designator
-- does not tell which it is for. A map that is wrong whichever it is has its
-- error all the same: a generic without an actual and without a default (LRM
-- 6.5.6.2), a default <> without a visible subprogram (LRM 6.5.6.2), more
-- actuals than generics they may be for, and an actual that names no
-- subprogram (LRM 6.5.7.2). p5 has two errors: no actual can be for the
-- function of a bit, so the two of integers have three.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: error[DT0351]: generic g has no actual and no default (LRM 6.5.6.2)
-- CHECK: error[DT0352]: generic g is associated more than once (LRM 6.5.7.2)
-- CHECK: error[DT0350]: no visible subprogram g has a profile conforming to generic g (default <>) (LRM 6.5.6.2, 4.10)
-- CHECK: error[DT0350]: the actual of generic g must be the name of a subprogram (LRM 6.5.7.2)
-- CHECK: error[DT0351]: generic g has no actual and no default (LRM 6.5.6.2)
-- CHECK: error[DT0352]: generic g is associated more than once (LRM 6.5.7.2)
-- CHECK: error[DT0352]: generic g is associated more than once (LRM 6.5.7.2)
-- CHECK: error[DT0351]: generic g has no actual and no default (LRM 6.5.6.2)
-- CHECK: error[DT0351]: generic g has no actual and no default (LRM 6.5.6.2)
-- CHECK: error[DT0352]: generic g is associated more than once (LRM 6.5.7.2)
-- CHECK: error[DT0350]: no visible subprogram g has a profile conforming to generic g (default <>) (LRM 6.5.6.2, 4.10)
-- CHECK: error[DT0350]: the actual of generic g must be the name of a subprogram (LRM 6.5.7.2)
-- CHECK: error[DT0351]: generic g has no actual and no default (LRM 6.5.6.2)
-- CHECK: error[DT0351]: generic g has no actual and no default (LRM 6.5.6.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package two is
  generic (function g(l : integer) return integer;
           function g(l, r : integer) return integer);
end package;
package box is
  generic (function g(l : integer) return integer is <>;
           function g(l, r : integer) return integer is <>);
end package;
package three is
  generic (function g(l : integer) return integer;
           function g(l, r : integer) return integer;
           function g(l : bit) return bit);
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
entity ebox is
  generic (function g(l : integer) return integer is <>;
           function g(l, r : integer) return integer is <>);
end entity;
architecture x of ebox is begin end architecture;
entity top is end entity;
architecture rtl of top is
  component ctwo is
    generic (function g(l : integer) return integer;
             function g(l, r : integer) return integer);
  end component;
  package p1 is new work.two generic map (g => work.fs.o);
  package p2 is new work.two generic map (g => work.fs.o, g => work.fs.o, g => work.fs.o);
  package p3 is new work.box generic map (g => work.fs.o);
  package p4 is new work.two generic map (g => 3, g => work.fs.o);
  package p5 is new work.three generic map (g => work.fs.o, g => work.fs.o, g => work.fs.o);
  package p6 is new work.two generic map (g => work.fs.u, g => work.fs.o, g => work.fs.o);
  package p7 is new work.two generic map (g => open, g => work.fs.o);
begin
  e1 : entity work.etwo generic map (g => work.fs.o);
  e2 : entity work.etwo generic map (g => work.fs.o, g => work.fs.o, g => work.fs.o);
  e3 : entity work.ebox generic map (g => work.fs.o);
  e4 : entity work.etwo generic map (g => 3, g => work.fs.o);
  c5 : component ctwo generic map (g => work.fs.o);
  b6 : block
    generic (function g(l : integer) return integer;
             function g(l, r : integer) return integer);
    generic map (g => work.fs.o);
  begin
  end block;
end architecture;
