-- A formal generic constant seen through a package instance is locally
-- static when it is declared with a locally static subtype and its actual
-- is a locally static expression (LRM 9.4.2 c): `work.p8.W`, and `K`,
-- which reads it. A formal left unassociated has no associated actual
-- (LRM 6.5.7.2), so `work.pd.W` takes its default and is only globally
-- static (LRM 9.4.3 c), and a case choice that names it is an error
-- (LRM 10.9). A formal whose subtype is not fully constrained (`S`) is
-- declared with no static subtype, so neither rule makes it static. NVC
-- 1.23.1 and GHDL 6.1.0 reject the choice `work.p8.W` as well, against
-- 9.4.2 c.
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.gp package t.vhd
-- CHECK-NEXT:   generic w : global subtype local
-- CHECK-NEXT:   49..50 4 : local
-- CHECK-NEXT:   generic s : unknown subtype unknown
-- CHECK-NEXT:   75..79 "ab" : local
-- CHECK-NEXT:   constant k : global subtype local
-- CHECK-NEXT:   108..113 W + 1 : global
-- CHECK-NEXT:   108..109 W : global
-- CHECK-NEXT:   112..113 1 : local
-- CHECK-NEXT: work.p8 package instance t.vhd
-- CHECK-NEXT:   164..165 8 : local
-- CHECK-NEXT:   172..177 "xyz" : local
-- CHECK-NEXT: work.pd package instance t.vhd
-- CHECK-NEXT: work.t entity t.vhd
-- CHECK-NEXT: work.t(a) architecture t.vhd
-- CHECK-NEXT:   493..494 0 : local
-- CHECK-NEXT:   513..514 x : none
-- CHECK-NEXT:   529..538 work.p8.W : local
-- CHECK-NEXT:   559..568 work.pd.W : global
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant a : local subtype local
-- CHECK-NEXT:   246..255 work.p8.W : local
-- CHECK-NEXT:   constant b : global subtype local
-- CHECK-NEXT:   283..292 work.pd.W : global
-- CHECK-NEXT:   constant c : local subtype local
-- CHECK-NEXT:   320..329 work.p8.K : local
-- CHECK-NEXT:   constant d : global subtype local
-- CHECK-NEXT:   357..366 work.pd.K : global
-- CHECK-NEXT:   constant e : none subtype none
-- CHECK-NEXT:   393..402 work.p8.S : none
-- CHECK-NEXT: t.vhd:559..568: error[DT0386]: this choice is only globally static, as w is a generic: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (constant W : natural := 4; constant S : string := "ab");
  constant K : natural := W + 1;
end;
package p8 is new work.gp generic map (W => 8, S => "xyz");
package pd is new work.gp;
package u is
  constant a : natural := work.p8.W;
  constant b : natural := work.pd.W;
  constant c : natural := work.p8.K;
  constant d : natural := work.pd.K;
  constant e : string := work.p8.S;
end;
entity t is end;
architecture a of t is
begin
  process
    variable x : natural := 0;
  begin
    case x is
      when work.p8.W => null;
      when work.pd.W => null;
      when others => null;
    end case;
    wait;
  end process;
end;
