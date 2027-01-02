-- A call in the right operand of `and`, `or`, `nand` and `nor` of BOOLEAN and BIT
-- is not executed where the left operand is static and decides (LRM 9.2.2): what
-- would be an error in it is none, an effect of it does not count, and a recursion
-- ends there.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 2
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign p : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (true nand ((v(1) = '1') and (not (true nand ((v(2) = '1') and (not (true nand false)))))))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign q : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (false or ((v(2) = '1') nor (not (false or ((v(3) = '1') nor false)))))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign r : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (not (false nor ((v(2) = '1') and (not (false nor ((v(3) = '1') and true))))))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign y(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '1'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign y(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign y(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ('1' nand v(i))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 6
-- CHECK-NEXT: item 6: assign y(3) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (a nor v(i))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 7
-- CHECK-NEXT: item 7: assign s : type 4, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (true and (i = 1))
-- FILE: t.vhd
entity top is
  port (v : in bit_vector(0 to 3); a : in bit; i : in integer range 0 to 3;
        y : out bit_vector(0 to 3); p, q, r, s : out boolean);
end entity;
architecture rtl of top is
  function some_zero(v : bit_vector; k : natural) return boolean is
  begin
    return k <= v'high nand (v(k) = '1' and not some_zero(v, k + 1));
  end function;
  function no_one(v : bit_vector; k : natural) return boolean is
  begin
    return k > v'high or (v(k) = '1' nor not no_one(v, k + 1));
  end function;
  function all_ones(v : bit_vector; k : natural) return boolean is
  begin
    return not (k > v'high nor (v(k) = '1' and all_ones(v, k + 1)));
  end function;
  function at(v : bit_vector; k : natural) return bit is
  begin
    return v(k);
  end function;
begin
  p <= some_zero(v, 1);
  q <= no_one(v, 2);
  r <= all_ones(v, 2);
  y(0) <= bit'('0') nand at(v, 7);
  y(1) <= bit'('1') nor at(v, 7);
  y(2) <= bit'('1') nand at(v, i);
  y(3) <= a nor at(v, i);
  process (all)
    variable n : natural;
    impure function next_one return boolean is
    begin
      n := n + 1;
      return n > 1;
    end function;
  begin
    n := i;
    s <= (false nand next_one) and not (true nor next_one) and n = 1;
  end process;
end architecture;
