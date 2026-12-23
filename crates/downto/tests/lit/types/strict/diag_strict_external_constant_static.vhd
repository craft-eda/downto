-- Under --strict, an external constant name, an alias of one, or a subtype
-- whose bound reads one, is DT0912 wherever a static or globally static
-- expression is required: the range of a for generate statement, the
-- condition of an if generate statement, the expression and choices of a
-- case generate statement and the default of an interface object (LRM
-- 11.8, 6.5.2). LRM 9.4.3 lists no external name among the globally
-- static primaries, item e covers only constants declared by a constant
-- declaration and item f only aliases of a globally static primary.
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.leaf entity t.vhd
-- CHECK-NEXT:   generic work.leaf.g : std.standard.integer
-- CHECK-NEXT: work.leaf(a) architecture t.vhd
-- CHECK-NEXT: work.pk package t.vhd
-- CHECK-NEXT:   alias work.pk.pa : object std.standard.integer
-- CHECK-NEXT: work.top entity t.vhd
-- CHECK-NEXT:   generic work.top.d : std.standard.integer
-- CHECK-NEXT: work.top(rtl) architecture t.vhd
-- CHECK-NEXT:   alias work.top(rtl).ag : object std.standard.integer
-- CHECK-NEXT:   subtype work.top(rtl).s : std.standard.integer range 0 to << constant .top.u.g : integer >>
-- CHECK-NEXT:   constant work.top(rtl).ks : work.top(rtl).s (base std.standard.integer)
-- CHECK-NEXT:   generate-parameter work.top(rtl).gf.i : untyped (needs-expression-typing)
-- CHECK-NEXT:   generate-parameter work.top(rtl).gs.i : work.top(rtl).s (base std.standard.integer)
-- CHECK-NEXT:   generate-parameter work.top(rtl).gk.i : std.standard.integer
-- CHECK-NEXT:   generate-parameter work.top(rtl).gp.i : std.standard.integer
-- CHECK-NEXT: t.vhd:221..254: error[DT0912]: the default expression of an interface object depends on an external constant name, which downto accepts where a static expression is required, as an external name is not a globally static primary; read literally, LRM 9.4.3 makes it not static (LRM 6.5.2, 9.4)
-- CHECK-NEXT: t.vhd:484..522: error[DT0912]: the discrete range of a for generate statement depends on an external constant name, which downto accepts where a static expression is required, as an external name is not a globally static primary; read literally, LRM 9.4.3 makes it not static (LRM 11.8, 9.4)
-- CHECK-NEXT: t.vhd:558..597: error[DT0912]: the condition of an if generate statement depends on an external constant name, which downto accepts where a static expression is required, as an external name is not a globally static primary; read literally, LRM 9.4.3 makes it not static (LRM 11.8, 9.4)
-- CHECK-NEXT: t.vhd:635..637: error[DT0912]: the expression of a case generate statement depends on an external constant name, which downto accepts where a static expression is required, as ag is an alias of a name that is not static; read literally, LRM 9.4.3 makes it not static (LRM 11.8, 9.4.3)
-- CHECK-NEXT: t.vhd:738..771: error[DT0912]: this choice depends on an external constant name, which downto accepts where a static expression is required, as an external name is not a globally static primary; read literally, LRM 9.4.3 makes it not static (LRM 11.8, 9.4.3)
-- CHECK-NEXT: t.vhd:836..837: error[DT0912]: the discrete range of a for generate statement depends on an external constant name, which downto accepts where a static expression is required; read literally, LRM 9.4.3 makes it not static (LRM 11.8, 9.4)
-- CHECK-NEXT: t.vhd:879..886: error[DT0912]: the discrete range of a for generate statement depends on an external constant name, which downto accepts where a static expression is required, as ks is a constant whose subtype is not globally static; read literally, LRM 9.4.3 makes it not static (LRM 11.8, 9.4)
-- CHECK-NEXT: t.vhd:928..943: error[DT0912]: the discrete range of a for generate statement depends on an external constant name, which downto accepts where a static expression is required, as pa is an alias of a name that is not static; read literally, LRM 9.4.3 makes it not static (LRM 11.8, 9.4)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pk is
  alias pa is << constant .top.u.g : integer >>;
end package;
entity leaf is generic (g : integer := 3); end entity;
architecture a of leaf is begin end architecture;
entity top is
  generic (d : integer := << constant .top.u.g : integer >>);
end entity;
architecture rtl of top is
  alias ag is << constant .top.u.g : integer >>;
  subtype s is integer range 0 to << constant .top.u.g : integer >>;
  constant ks : s := 1;
begin
  u : entity work.leaf;
  gf : for i in 0 to << constant .top.u.g : integer >> generate
  end generate;
  gi : if (<< constant .top.u.g : integer >>) = 3 generate
  end generate;
  gc : case ag generate
    when 3 => end;
    when others => end;
  end generate;
  gw : case d generate
    when << constant .top.u.g : integer >> => end;
    when others => end;
  end generate;
  gs : for i in s generate
  end generate;
  gk : for i in 0 to ks generate
  end generate;
  gp : for i in 0 to work.pk.pa generate
  end generate;
end architecture;
