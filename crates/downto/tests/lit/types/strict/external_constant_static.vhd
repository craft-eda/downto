-- By default an external constant name, an alias of one, or a subtype
-- whose bound reads one, is accepted where a static or globally static
-- expression is required, and nothing is reported; --strict reports
-- DT0912 (LRM 9.4.3, 11.8).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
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
