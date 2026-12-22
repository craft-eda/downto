-- A subtype declared by 'ELEMENT of an array type whose element subtype
-- depends on a generic is globally static, so its 'LENGTH is a globally
-- static attribute and no locally static choice (LRM 9.4.2, 9.4.3, 10.9).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.elem entity t.vhd
-- CHECK-NEXT:   generic w : global subtype local
-- CHECK-NEXT:   42..43 4 : local
-- CHECK-NEXT: work.elem(a) architecture t.vhd
-- CHECK-NEXT:   subtype word_t : subtype global
-- CHECK-NEXT:   108..122 w - 1 downto 0 : global
-- CHECK-NEXT:   108..113 w - 1 : global
-- CHECK-NEXT:   108..109 w : global
-- CHECK-NEXT:   112..113 1 : local
-- CHECK-NEXT:   121..122 0 : local
-- CHECK-NEXT:   type word_array : subtype none
-- CHECK-NEXT:   subtype hw : subtype unknown
-- CHECK-NEXT:   262..263 0 : local
-- CHECK-NEXT:   282..283 n : none
-- CHECK-NEXT:   298..307 hw'length : global
-- CHECK-NEXT: t.vhd:298..307: error[DT0386]: this choice is only globally static, as the subtype of hw is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity elem is
  generic (w : positive := 4);
end;
architecture a of elem is
  subtype word_t is bit_vector(w - 1 downto 0);
  type word_array is array (natural range <>) of word_t;
  subtype hw is word_array'element;
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when hw'length => null;
      when others => null;
    end case;
    wait;
  end process;
end;
