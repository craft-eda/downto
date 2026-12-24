-- An alias of an external name declared in a process has the subtype of
-- the indication, whose bound ca(1) is locally static (LRM 8.7, 9.4.2), so
-- the 'LENGTH of the alias is a locally static choice of the case
-- statement in the same process (LRM 9.4.2 f, 10.9).
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.t(a) architecture t.vhd
-- CHECK:   alias x1 : unknown subtype local
-- CHECK-NEXT:   179..223 <<signal .t.q : bit_vector(ca(1) downto 0)>> : unknown
-- CHECK:   289..298 x1'length : local
-- CHECK-NEXT:   289..291 x1 : unknown
-- CHECK-NOT: error
-- FILE: t.vhd
entity t is end;
architecture a of t is
  type iv is array (0 to 1) of integer;
  constant ca : iv := (4, 5);
  signal q : bit_vector(3 downto 0);
begin
  process
    alias x1 is <<signal .t.q : bit_vector(ca(1) downto 0)>>;
    variable n : integer := 0;
  begin
    case n is
      when x1'length => null;
      when others => null;
    end case;
    wait;
  end process;
end;
