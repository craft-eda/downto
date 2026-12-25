-- A choice that is a null range gives no value (LRM 5.2.1, 10.9), so it
-- neither repeats a value nor gives one outside the subtype of the
-- expression, whatever its bounds. A value it seems to name is missing.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: t.vhd:272..277: error[DT0438]: value 3 of the subtype integer range 0 to 3 of this expression is given by no choice (LRM 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (digit : in natural range 0 to 3; y, z : out bit);
end entity;

architecture a of e is
begin
  process (digit)
  begin
    case digit is
      when 0 to 3 => y <= '1';
      when 4 to 3 => y <= '0';
      when 2 to 1 => y <= '0';
    end case;
    case digit is
      when 0 to 2 => z <= '1';
      when 3 to 2 => z <= '0';
    end case;
  end process;
end architecture;
