-- 'others' must be the only choice of the last case alternative; otherwise DT0112.
-- RUN: not downto hir --bodies --unit work.e e.vhd 2>&1 | FileCheck %s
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
-- CHECK-NEXT: when others
-- CHECK-NEXT: null
-- CHECK-NEXT: when "0000"
-- CHECK-NEXT: null
-- CHECK-NEXT: case v
-- CHECK-NEXT: when (| "0000" others)
-- CHECK-NEXT: null
-- CHECK-NEXT: wait
-- CHECK-NEXT: e.vhd:154..160: error[DT0112]: 'others' must be the only choice of the last alternative
-- CHECK-NEXT: e.vhd:245..251: error[DT0112]: 'others' must be the only choice of the last alternative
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
      when others => null;
      when "0000" => null;
    end case;
    case v is
      when "0000" | others => null;
    end case;
    wait;
  end process;
end architecture;
