-- Under --strict the forms of LRM 9.4.3 that read an external name report
-- nothing: a constant declared by a constant declaration with a globally
-- static subtype, whatever its initial value (item e), an alias of one
-- (item f), and a value attribute whose prefix is an external constant or
-- signal name of a static subtype (item k).
-- RUN: downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.leaf entity t.vhd
-- CHECK-NEXT:   generic work.leaf.g : std.standard.integer
-- CHECK-NEXT:   generic work.leaf.v : std.standard.bit_vector(3 downto 0)
-- CHECK-NEXT:   port work.leaf.p : std.standard.bit_vector(3 downto 0)
-- CHECK-NEXT: work.leaf(a) architecture t.vhd
-- CHECK-NEXT: work.top entity t.vhd
-- CHECK-NEXT: work.top(rtl) architecture t.vhd
-- CHECK-NEXT:   constant work.top(rtl).k : std.standard.integer
-- CHECK-NEXT:   alias work.top(rtl).ak : object std.standard.integer
-- CHECK-NEXT:   generate-parameter work.top(rtl).gk.i : std.standard.integer
-- CHECK-NEXT:   generate-parameter work.top(rtl).gl.i : std.standard.integer
-- CHECK-NEXT:   generate-parameter work.top(rtl).gs.i : std.standard.integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (g : integer := 3; v : bit_vector(3 downto 0) := "0000");
  port (p : in bit_vector(3 downto 0) := "0000");
end entity;
architecture a of leaf is begin end architecture;
entity top is end entity;
architecture rtl of top is
  constant k : integer := << constant .top.u.g : integer >>;
  alias ak is k;
begin
  u : entity work.leaf;
  gk : for i in 0 to k generate
  end generate;
  ga : if ak = 3 generate
  end generate;
  gl : for i in 0 to << constant .top.u.v : bit_vector(3 downto 0) >>'length generate
  end generate;
  gs : for i in 0 to << signal .top.u.p : bit_vector(3 downto 0) >>'length generate
  end generate;
end architecture;
