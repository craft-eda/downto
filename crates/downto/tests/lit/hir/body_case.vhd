-- Case statements keep the selector and each alternative's choices.
-- RUN: downto hir --bodies --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 signal s : (subtype bit)
-- CHECK-NEXT: 1 signal t : (subtype bit)
-- CHECK-NEXT: 2 signal v : (subtype bit_vector (index (downto 3 0)))
-- CHECK-NEXT: process
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: process
-- CHECK-NEXT: body process
-- CHECK-NEXT: case v
-- CHECK-NEXT: when (| "0000" "1111")
-- CHECK-NEXT: signal-assign s <= ['1']
-- CHECK-NEXT: when (to "0001" "0010")
-- CHECK-NEXT: null
-- CHECK-NEXT: when others
-- CHECK-NEXT: signal-assign s <= ['0']
-- CHECK-NEXT: case? v
-- CHECK-NEXT: when "1---"
-- CHECK-NEXT: null
-- CHECK-NEXT: when others
-- CHECK-NEXT: null
-- CHECK-NEXT: wait
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s, t : bit;
  signal v : bit_vector(3 downto 0);
begin
  process
  begin
    case v is
      when "0000" | "1111" => s <= '1';
      when "0001" to "0010" => null;
      when others => s <= '0';
    end case;
    case? v is
      when "1---" => null;
      when others => null;
    end case?;
    wait;
  end process;
end architecture;
