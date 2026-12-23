-- `(open)` below the outermost level of nested arrays leaves the index
-- ranges of that element open where its mark leaves them open (LRM
-- 5.3.2.2), so the subtype is partially constrained, not fully constrained
-- (LRM 5.1), and not a locally static subtype (LRM 9.4.2): q3d and q3,
-- formed directly or by an index constraint on p3, at three levels; q4
-- and q4b at four levels, with the open level innermost or in the middle;
-- the array type ar of a record subtype rq whose element f is so
-- constrained. Each 'LENGTH of them is no locally static choice (LRM
-- 10.9). k3, k4, k4b and ak give every index range and stay locally
-- static; rp, like p3 and p4, leaves an index range open.
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.t(a) architecture t.vhd
-- CHECK:   subtype q3d : subtype none
-- CHECK:   subtype p3 : subtype none
-- CHECK:   subtype q3 : subtype none
-- CHECK:   subtype k3 : subtype local
-- CHECK:   subtype q4 : subtype none
-- CHECK:   subtype q4b : subtype none
-- CHECK:   subtype k4 : subtype local
-- CHECK:   subtype p4 : subtype none
-- CHECK:   subtype k4b : subtype local
-- CHECK:   subtype rq : subtype none
-- CHECK:   subtype rk : subtype local
-- CHECK:   subtype rp : subtype none
-- CHECK:   type ar : subtype none
-- CHECK:   type ak : subtype local
-- CHECK:   937..947 q3d'length : global
-- CHECK:   968..977 q3'length : global
-- CHECK:   1003..1012 k3'length : local
-- CHECK:   1038..1047 q4'length : global
-- CHECK:   1073..1083 q4b'length : global
-- CHECK:   1109..1118 k4'length : local
-- CHECK:   1144..1154 k4b'length : local
-- CHECK:   1180..1189 ar'length : global
-- CHECK:   1215..1224 ak'length : local
-- CHECK: t.vhd:937..947: error[DT0386]: this choice is only globally static, as the subtype of q3d is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK: t.vhd:968..982: error[DT0386]: this choice is only globally static, as the subtype of q3 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK: t.vhd:1038..1052: error[DT0386]: this choice is only globally static, as the subtype of q4 is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK: t.vhd:1073..1088: error[DT0386]: this choice is only globally static, as the subtype of q4b is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK: t.vhd:1180..1194: error[DT0386]: this choice is only globally static, as the subtype of ar is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: error
-- FILE: t.vhd
entity t is end;
architecture a of t is
  type u2 is array (natural range <>) of bit_vector;
  type u3 is array (natural range <>) of u2;
  type u4 is array (natural range <>) of u3;
  subtype q3d is u3(0 to 1)(open)(3 downto 0);
  subtype p3 is u3(open)(open)(3 downto 0);
  subtype q3 is p3(0 to 1);
  subtype k3 is u3(0 to 1)(0 to 2)(3 downto 0);
  subtype q4 is u4(0 to 1)(0 to 1)(open)(3 downto 0);
  subtype q4b is u4(0 to 1)(open)(0 to 2)(3 downto 0);
  subtype k4 is u4(0 to 1)(0 to 1)(0 to 2)(3 downto 0);
  subtype p4 is u4(open)(0 to 1)(0 to 2)(3 downto 0);
  subtype k4b is p4(0 to 3);
  type rr is record f : u3; end record;
  subtype rq is rr(f(0 to 1)(open)(3 downto 0));
  subtype rk is rr(f(0 to 1)(0 to 2)(3 downto 0));
  subtype rp is rr(f(open)(0 to 2)(3 downto 0));
  type ar is array (0 to 1) of rq;
  type ak is array (0 to 1) of rk;
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when q3d'length => null;
      when q3'length + 10 => null;
      when k3'length + 20 => null;
      when q4'length + 30 => null;
      when q4b'length + 40 => null;
      when k4'length + 50 => null;
      when k4b'length + 60 => null;
      when ar'length + 70 => null;
      when ak'length + 80 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
