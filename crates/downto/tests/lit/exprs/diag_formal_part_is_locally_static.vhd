-- In the index of a formal part the formals hide what is declared outside (LRM
-- 12.3): `i` is the port or parameter, not the constant. That is no locally
-- static expression, which the formal part of an individual association needs
-- (6.5.7.1, 8.1, 9.4.2). A generic of the entity around or an index computed from one
-- is none either, and an attribute of the formal is one where its subtype is
-- locally static.
-- RUN: not downto exprs --unit work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0386]: this index or range of a formal part is not static, as i is a port: it must be locally static (LRM 6.5.7.1, 8.1, 9.4.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0386]: this index or range of a formal part is only globally static, as g is a generic: it must be locally static (LRM 6.5.7.1, 8.1, 9.4.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0386]: this index or range of a formal part is only globally static, as g is a generic: it must be locally static (LRM 6.5.7.1, 8.1, 9.4.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0386]: this index or range of a formal part is only globally static, as g is a generic: it must be locally static (LRM 6.5.7.1, 8.1, 9.4.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0386]: this index or range of a formal part is not static, as i is a parameter: it must be locally static (LRM 6.5.7.1, 8.1, 9.4.2)
-- FILE: t.vhd
entity leaf is
  generic (n : natural := 1);
  port (i : in natural; x : in bit_vector(1 downto 0); y : in bit_vector(n downto 0));
end entity;
architecture rtl of leaf is begin end architecture;
entity top is
  generic (g : natural := 0);
end entity;
architecture rtl of top is
  constant i, c : natural := 0;
  signal a, b : bit;
  procedure pr (i : natural; signal x : in bit_vector(1 downto 0)) is begin end procedure;
begin
  legal : entity work.leaf
    port map (i => c, x(c) => a, x(x'high) => b, y(c + 1 downto c) => "00");
  index : entity work.leaf
    port map (i => c, x(i) => a, x(1) => b, y => "00");
  generics : entity work.leaf
    port map (i => c, x(g) => a, x(g + 1) => b, y(g + 1 downto g) => "00");
  pr (i => c, x(i) => a, x(1) => b);
  pr (i => c, x(c) => a, x(1) => b);
end architecture;
