-- 'ELEMENT of an array type, or of a constant of it, whose element subtype
-- depends on a generic denotes a globally static subtype, so its 'LENGTH
-- is no locally static case choice (LRM 9.4.2 f, 9.4.3, 10.9, 16.2.3).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.el entity t.vhd
-- CHECK-NEXT:   generic w : global subtype local
-- CHECK-NEXT:   40..41 4 : local
-- CHECK-NEXT: work.el(a) architecture t.vhd
-- CHECK-NEXT:   subtype word_t : subtype global
-- CHECK-NEXT:   104..118 w - 1 downto 0 : global
-- CHECK-NEXT:   104..109 w - 1 : global
-- CHECK-NEXT:   104..105 w : global
-- CHECK-NEXT:   108..109 1 : local
-- CHECK-NEXT:   117..118 0 : local
-- CHECK-NEXT:   type la : subtype none
-- CHECK-NEXT:   constant m : global subtype global
-- CHECK-NEXT:   191..203 (x"1", x"2") : local
-- CHECK-NEXT:   192..196 x"1" : local
-- CHECK-NEXT:   198..202 x"2" : local
-- CHECK-NEXT:   249..250 0 : local
-- CHECK-NEXT:   269..270 n : none
-- CHECK-NEXT:   285..302 la'element'length : global
-- CHECK-NEXT:   323..343 m'element'length + 1 : global
-- CHECK-NEXT:   323..339 m'element'length : global
-- CHECK-NEXT:   342..343 1 : local
-- CHECK-NEXT: t.vhd:285..302: error[DT0386]: this choice is only globally static, as the subtype la'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:323..343: error[DT0386]: this choice is only globally static, as the subtype m'element denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity el is
  generic (w : positive := 4);
end;
architecture a of el is
  subtype word_t is bit_vector(w - 1 downto 0);
  type la is array (natural range <>) of word_t;
  constant m : la := (x"1", x"2");
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when la'element'length => null;
      when m'element'length + 1 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
