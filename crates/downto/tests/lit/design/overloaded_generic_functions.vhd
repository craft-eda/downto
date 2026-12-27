-- Which of the generic functions g a formal of a generic map names is told by
-- the profile of the actual (LRM 6.5.7.2, 12.3, 12.5); the other one has its
-- default (LRM 6.5.6.2). The default map aspect of a component associates each
-- with the local one of its profile (LRM 7.3.3). In u2, "-" conforms to both,
-- so what they denote is not known; nor is it in the binding indications.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.sub(x)
-- CHECK: architecture
-- CHECK: generic g : subprogram is work.fs.b[std.standard.integer, std.standard.integer return std.standard.integer] at
-- CHECK-NEXT: generic g : subprogram is work.fs.u[std.standard.integer return std.standard.integer] at
-- CHECK: unit 1: work.sub(x)
-- CHECK: architecture
-- CHECK: generic g : subprogram is work.fs.b[std.standard.integer, std.standard.integer return std.standard.integer] at
-- CHECK-NEXT: generic g : subprogram is predefined unary Abs of std.standard.integer at
-- CHECK: unit 2: work.sub(x)
-- CHECK: architecture
-- CHECK: generic g : subprogram is unknown 0 at
-- CHECK-NEXT: generic g : subprogram is unknown 1 at
-- CHECK: unit 3: work.sub(x)
-- CHECK: architecture
-- CHECK: generic g : subprogram is predefined binary Mod of std.standard.integer at
-- CHECK-NEXT: generic g : subprogram is work.fs.u[std.standard.integer return std.standard.integer] at
-- CHECK: unit 4: work.sub(x)
-- CHECK: architecture
-- CHECK: generic g : subprogram is unknown 0 at
-- CHECK-NEXT: generic g : subprogram is unknown 1 at
-- CHECK: unit 5: work.sub(x)
-- CHECK: architecture
-- CHECK: generic g : subprogram is unknown 0 at
-- CHECK-NEXT: generic g : subprogram is unknown 1 at
-- CHECK: unit 6: work.top(rtl)
-- CHECK: instance u0 in block 0: unit 0 at
-- CHECK: instance u1 in block 0: unit 1 at
-- CHECK: instance u2 in block 0: unit 2 at
-- CHECK: instance u3 in block 0: unit 3 at
-- CHECK: instance u4 in block 0: unit 0 [component work.top(rtl).sub] at
-- CHECK: instance u5 in block 0: unit 1 [component work.top(rtl).sub] at
-- CHECK: instance u6 in block 0: unit 4 [component work.top(rtl).c2] at
-- CHECK: instance u7 in block 0: unit 5 [component work.top(rtl).c3] at
-- CHECK: instance u8 in block 0: unit 0 at
-- CHECK-NOT: error
-- FILE: t.vhd
package fs is
  function b(l, r : integer) return integer;
  function u(l : integer) return integer;
end package;
package body fs is
  function b(l, r : integer) return integer is begin return l * r; end;
  function u(l : integer) return integer is begin return 100 + l; end;
end package body;
entity sub is
  generic (function g(l, r : integer) return integer is work.fs.b;
           function g(l : integer) return integer is work.fs.u);
end entity;
architecture x of sub is
  constant c2 : integer := g(4, 5);
  constant c1 : integer := g(7);
begin end architecture;
entity top is end entity;
architecture rtl of top is
  component sub is
    generic (function g(l : integer) return integer is work.fs.u;
             function g(l, r : integer) return integer is work.fs.b);
  end component;
  component c2 is
    generic (function g(l : integer) return integer;
             function g(l, r : integer) return integer);
  end component;
  component c3 is
    generic (function g1(l : integer) return integer;
             function g2(l, r : integer) return integer);
  end component;
  for all : c2 use entity work.sub generic map (g => g, g => g);
  for all : c3 use entity work.sub generic map (g => g1, g => g2);
begin
  u0 : entity work.sub;
  u1 : entity work.sub generic map (g => "abs");
  u2 : entity work.sub generic map (g => "-");
  u3 : entity work.sub generic map (g => "mod");
  u4 : component sub;
  u5 : component sub generic map (g => "abs");
  u6 : component c2 generic map (g => "abs", g => "mod");
  u7 : component c3 generic map (g1 => "abs", g2 => "mod");
  u8 : entity work.sub generic map (g => open);
end architecture;
