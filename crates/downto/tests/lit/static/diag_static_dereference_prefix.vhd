-- The object a dereference denotes is a variable whose subtype is the
-- designated subtype of the access type (LRM 5.4.1, 9.3.7): 'LENGTH of it
-- is locally static where that subtype is (vl), also for an access type
-- of a package instance under the classes of the instance's generics (vp,
-- vn; LRM 9.4.2 c, f), and otherwise globally static, as the designated
-- object is a variable not of an access type (vg, vu, vj; LRM 9.4.3), and
-- reported as a case choice (LRM 10.9).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.dr entity t.vhd
-- CHECK-NEXT:   generic g : global subtype local
-- CHECK-NEXT:   219..220 3 : local
-- CHECK-NEXT: work.dr(a) architecture t.vhd
-- CHECK-NEXT:   298..299 g : global
-- CHECK-NEXT:   type ag : subtype local
-- CHECK-NEXT:   333..343 g downto 0 : global
-- CHECK-NEXT:   333..334 g : global
-- CHECK-NEXT:   342..343 0 : local
-- CHECK-NEXT:   type al : subtype local
-- CHECK-NEXT:   377..387 3 downto 0 : local
-- CHECK-NEXT:   377..378 3 : local
-- CHECK-NEXT:   386..387 0 : local
-- CHECK-NEXT:   type au : subtype local
-- CHECK-NEXT:   466..467 0 : local
-- CHECK-NEXT:   637..638 n : none
-- CHECK-NEXT:   653..666 vg.all'length : global
-- CHECK-NEXT:   653..659 vg.all : none
-- CHECK-NEXT:   653..655 vg : none
-- CHECK-NEXT:   687..705 vl.all'length + 10 : local
-- CHECK-NEXT:   687..700 vl.all'length : local
-- CHECK-NEXT:   687..693 vl.all : none
-- CHECK-NEXT:   687..689 vl : none
-- CHECK-NEXT:   703..705 10 : local
-- CHECK-NEXT:   726..744 vu.all'length + 20 : global
-- CHECK-NEXT:   726..739 vu.all'length : global
-- CHECK-NEXT:   726..732 vu.all : none
-- CHECK-NEXT:   726..728 vu : none
-- CHECK-NEXT:   742..744 20 : local
-- CHECK-NEXT:   765..783 vp.all'length + 30 : local
-- CHECK-NEXT:   765..778 vp.all'length : local
-- CHECK-NEXT:   765..771 vp.all : none
-- CHECK-NEXT:   765..767 vp : none
-- CHECK-NEXT:   781..783 30 : local
-- CHECK-NEXT:   804..822 vn.all'length + 40 : local
-- CHECK-NEXT:   804..817 vn.all'length : local
-- CHECK-NEXT:   804..810 vn.all : none
-- CHECK-NEXT:   804..806 vn : none
-- CHECK-NEXT:   820..822 40 : local
-- CHECK-NEXT:   843..861 vj.all'length + 50 : global
-- CHECK-NEXT:   843..856 vj.all'length : global
-- CHECK-NEXT:   843..849 vj.all : none
-- CHECK-NEXT:   843..845 vj : none
-- CHECK-NEXT:   859..861 50 : local
-- CHECK-NEXT: work.gp package t.vhd
-- CHECK-NEXT:   generic n : global subtype local
-- CHECK-NEXT:   type ap : subtype local
-- CHECK-NEXT:   70..80 3 downto 0 : local
-- CHECK-NEXT:   70..71 3 : local
-- CHECK-NEXT:   79..80 0 : local
-- CHECK-NEXT:   type an : subtype local
-- CHECK-NEXT:   114..124 n downto 0 : global
-- CHECK-NEXT:   114..115 n : global
-- CHECK-NEXT:   123..124 0 : local
-- CHECK-NEXT: work.pi package instance t.vhd
-- CHECK-NEXT:   176..177 1 : local
-- CHECK-NEXT: t.vhd:653..666: error[DT0386]: this choice is only globally static, as the designated subtype of the type of vg is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:726..744: error[DT0386]: this choice is only globally static, as the designated subtype of the type of vu is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:843..861: error[DT0386]: this choice is only globally static, as the designated subtype of the type of vj is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (n : natural);
  type ap is access bit_vector(3 downto 0);
  type an is access bit_vector(n downto 0);
end;
package pi is new work.gp generic map (n => 1);
entity dr is
  generic (g : natural := 3);
end;
architecture a of dr is
  package pj is new work.gp generic map (n => g);
  type ag is access bit_vector(g downto 0);
  type al is access bit_vector(3 downto 0);
  type au is access bit_vector;
begin
  process
    variable n : integer := 0;
    variable vg : ag;
    variable vl : al;
    variable vu : au;
    variable vp : work.pi.ap;
    variable vn : work.pi.an;
    variable vj : pj.an;
  begin
    case n is
      when vg.all'length => null;
      when vl.all'length + 10 => null;
      when vu.all'length + 20 => null;
      when vp.all'length + 30 => null;
      when vn.all'length + 40 => null;
      when vj.all'length + 50 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
