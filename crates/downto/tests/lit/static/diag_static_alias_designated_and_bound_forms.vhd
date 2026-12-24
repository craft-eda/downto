-- A dereference has the designated subtype of its access type, as the
-- access type definition writes it: globally static for one that depends
-- on a generic (dg) and locally static for one that does not (dl; LRM
-- 5.3.2.2, 5.4.1, 9.3.7); as a dereference is not a static name, each
-- alias of one is also an error (DT0333; LRM 6.6.2 c, 8.1) and keeps its
-- class. An external name has the subtype of its indication: a call of a
-- function that is
-- not one of LRM 9.4.2 e, a conversion of a generic or an element of a
-- constant that depends on a generic is not locally static (x1 to x4; LRM
-- 8.7, 9.4.2 e, 9.4.3). An element or slice of a record element of a port
-- of an unconstrained record type takes its index ranges from the actual
-- and is not locally static (e, s; LRM 5.3.2.2). Each of these that is
-- not locally static is reported as a case choice (LRM 10.9).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.ex5 entity t.vhd
-- CHECK-NEXT:   generic g : global subtype local
-- CHECK-NEXT:   354..355 3 : local
-- CHECK-NEXT: work.ex5(a) architecture t.vhd
-- CHECK-NEXT:   constant cr : global subtype local
-- CHECK-NEXT:   435..443 (m => g) : global
-- CHECK-NEXT:   441..442 g : global
-- CHECK-NEXT:   type accg : subtype local
-- CHECK-NEXT:   478..488 g downto 0 : global
-- CHECK-NEXT:   478..479 g : global
-- CHECK-NEXT:   487..488 0 : local
-- CHECK-NEXT:   type accl : subtype local
-- CHECK-NEXT:   524..534 3 downto 0 : local
-- CHECK-NEXT:   524..525 3 : local
-- CHECK-NEXT:   533..534 0 : local
-- CHECK-NEXT:   alias e : none subtype unknown
-- CHECK-NEXT:   563..570 pr.f(0) : none
-- CHECK-NEXT:   563..567 pr.f : none
-- CHECK-NEXT:   563..565 pr : none
-- CHECK-NEXT:   568..569 0 : local
-- CHECK-NEXT:   alias s : none subtype unknown
-- CHECK-NEXT:   590..602 pr.f(0 to 1) : none
-- CHECK-NEXT:   590..594 pr.f : none
-- CHECK-NEXT:   590..592 pr : none
-- CHECK-NEXT:   595..601 0 to 1 : local
-- CHECK-NEXT:   595..596 0 : local
-- CHECK-NEXT:   600..601 1 : local
-- CHECK-NEXT:   648..649 0 : local
-- CHECK-NEXT:   alias dg : none subtype global
-- CHECK-NEXT:   728..734 pg.all : none
-- CHECK-NEXT:   728..730 pg : none
-- CHECK-NEXT:   alias dl : none subtype local
-- CHECK-NEXT:   765..771 pl.all : none
-- CHECK-NEXT:   765..767 pl : none
-- CHECK-NEXT:   alias x1 : unknown subtype global
-- CHECK-NEXT:   789..834 <<signal .ex5.q : bit_vector(f(g) downto 0)>> : unknown
-- CHECK-NEXT:   alias x2 : unknown subtype global
-- CHECK-NEXT:   852..897 <<signal .ex5.q : bit_vector(f(3) downto 0)>> : unknown
-- CHECK-NEXT:   alias x3 : unknown subtype global
-- CHECK-NEXT:   915..966 <<signal .ex5.q : bit_vector(integer(g) downto 0)>> : unknown
-- CHECK-NEXT:   alias x4 : unknown subtype global
-- CHECK-NEXT:   984..1029 <<signal .ex5.q : bit_vector(cr.m downto 0)>> : unknown
-- CHECK-NEXT:   1048..1049 n : none
-- CHECK-NEXT:   1064..1073 dg'length : global
-- CHECK-NEXT:   1064..1066 dg : none
-- CHECK-NEXT:   1094..1108 dl'length + 10 : local
-- CHECK-NEXT:   1094..1103 dl'length : local
-- CHECK-NEXT:   1094..1096 dl : none
-- CHECK-NEXT:   1106..1108 10 : local
-- CHECK-NEXT:   1129..1143 x1'length + 20 : global
-- CHECK-NEXT:   1129..1138 x1'length : global
-- CHECK-NEXT:   1129..1131 x1 : unknown
-- CHECK-NEXT:   1141..1143 20 : local
-- CHECK-NEXT:   1164..1178 x2'length + 30 : global
-- CHECK-NEXT:   1164..1173 x2'length : global
-- CHECK-NEXT:   1164..1166 x2 : unknown
-- CHECK-NEXT:   1176..1178 30 : local
-- CHECK-NEXT:   1199..1213 x3'length + 40 : global
-- CHECK-NEXT:   1199..1208 x3'length : global
-- CHECK-NEXT:   1199..1201 x3 : unknown
-- CHECK-NEXT:   1211..1213 40 : local
-- CHECK-NEXT:   1234..1248 x4'length + 50 : global
-- CHECK-NEXT:   1234..1243 x4'length : global
-- CHECK-NEXT:   1234..1236 x4 : unknown
-- CHECK-NEXT:   1246..1248 50 : local
-- CHECK-NEXT:   1269..1282 e'length + 60 : global
-- CHECK-NEXT:   1269..1277 e'length : global
-- CHECK-NEXT:   1269..1270 e : none
-- CHECK-NEXT:   1280..1282 60 : local
-- CHECK-NEXT:   1303..1316 s'length + 70 : global
-- CHECK-NEXT:   1303..1311 s'length : global
-- CHECK-NEXT:   1303..1304 s : none
-- CHECK-NEXT:   1314..1316 70 : local
-- CHECK-NEXT: work.rp5 package t.vhd
-- CHECK-NEXT:   type uu : subtype none
-- CHECK-NEXT:   type recu : subtype none
-- CHECK-NEXT:   type recm : subtype local
-- CHECK-NEXT: work.rp5 package body t.vhd
-- CHECK-NEXT:   283..284 x : none
-- CHECK-NEXT: t.vhd:728..734: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:765..771: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:1064..1073: error[DT0386]: this choice is only globally static, as the subtype of dg is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1129..1143: error[DT0386]: this choice is only globally static, as the subtype of x1 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1164..1178: error[DT0386]: this choice is only globally static, as the subtype of x2 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1199..1213: error[DT0386]: this choice is only globally static, as the subtype of x3 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1234..1248: error[DT0386]: this choice is only globally static, as the subtype of x4 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1269..1282: error[DT0386]: this choice is only globally static, as the subtype of e is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:1303..1316: error[DT0386]: this choice is only globally static, as the subtype of s is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package rp5 is
  type uu is array (natural range <>) of bit_vector;
  type recu is record f : uu; end record;
  type recm is record m : natural; end record;
  function f (x : natural) return natural;
end;
package body rp5 is
  function f (x : natural) return natural is begin return x; end;
end;
use work.rp5.all;
entity ex5 is
  generic (g : natural := 3);
  port (pr : in recu);
end;
architecture a of ex5 is
  constant cr : recm := (m => g);
  type accg is access bit_vector(g downto 0);
  type accl is access bit_vector(3 downto 0);
  alias e : bit_vector is pr.f(0);
  alias s : uu is pr.f(0 to 1);
begin
  process
    variable n : integer := 0;
    variable pg : accg;
    variable pl : accl;
    alias dg : bit_vector is pg.all;
    alias dl : bit_vector is pl.all;
    alias x1 is <<signal .ex5.q : bit_vector(f(g) downto 0)>>;
    alias x2 is <<signal .ex5.q : bit_vector(f(3) downto 0)>>;
    alias x3 is <<signal .ex5.q : bit_vector(integer(g) downto 0)>>;
    alias x4 is <<signal .ex5.q : bit_vector(cr.m downto 0)>>;
  begin
    case n is
      when dg'length => null;
      when dl'length + 10 => null;
      when x1'length + 20 => null;
      when x2'length + 30 => null;
      when x3'length + 40 => null;
      when x4'length + 50 => null;
      when e'length + 60 => null;
      when s'length + 70 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
