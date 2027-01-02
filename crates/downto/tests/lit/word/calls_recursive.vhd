-- A call of a subprogram by itself (WS-9, RTL 8.2.2). Each call has objects of its
-- own (LRM 14.6): after an inner one ends, the parameters and variables of the outer
-- one are what they were, and it can go on to assign them. A static value in front of
-- a call, in a condition before it or on the left of `and` or `or`, can leave it out
-- (LRM 9.2.2), and that ends a recursion too.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 29 : type 1 = v(2)
-- CHECK-NEXT: expr 83 : type 6 = (a xor v(2))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign y(0) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (((v(0) xor v(1)) xor v(2)) xor v(3))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign y(1) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (((not (not a)) and v(2)) and v(3))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign y(3) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select ((not v(1)) = '1'): expr 29, else (not expr 29)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign y(4) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (false or ((v(1) = '1') and (false or ((v(2) = '1') and (false or ((v(3) = '1') and true)))))): '1', else '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign y(5) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (not (true and ((v(1) = '1') or (not (not (true and ((v(2) = '1') or (not (not (true and ((v(3) = '1') or false))))))))))): '1', else '0'
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign y(2) : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (a and (expr 83 and (expr 83 xor v(1))))
-- CHECK-NEXT: sources of y: item 0, item 1, item 2, item 3, item 4, item 5; unresolved
-- FILE: t.vhd
entity top is
  port (v : in bit_vector(0 to 3); a : in bit; y : out bit_vector(0 to 5));
end entity;
architecture rtl of top is
  function parity(v : bit_vector; k : natural) return bit is
  begin
    if k = 0 then
      return v(0);
    end if;
    return parity(v, k - 1) xor v(k);
  end function;
  function ladder(v : bit_vector; k : natural) return bit is
  begin
    if k = 0 then
      return '0';
    elsif ladder(v, k - 1) = '1' then
      return v(k);
    else
      return not v(k);
    end if;
  end function;
  function ones(v : bit_vector; k : natural) return boolean is
  begin
    return k > v'high or (v(k) = '1' and ones(v, k + 1));
  end function;
  function none(v : bit_vector; k : natural) return boolean is
  begin
    return not (k <= v'high and (v(k) = '1' or not none(v, k + 1)));
  end function;
  function chain(v : bit_vector; k : natural; x : bit) return bit is
    variable r : bit := x;
    variable n : natural := k;
  begin
    if k > 0 then
      r := chain(v, k - 1, not x);
      n := n + 1;
      r := r and v(n);
    end if;
    return r;
  end function;
begin
  y(0) <= parity(v, 3);
  y(1) <= chain(v, 2, a);
  y(3) <= ladder(v, 2);
  y(4) <= '1' when ones(v, 1) else '0';
  y(5) <= '1' when none(v, 1) else '0';
  process (all)
    variable r : bit;
    procedure fill(k : natural; variable r : inout bit) is
      variable t : bit := r;
    begin
      if k > 0 then
        t := t xor v(k);
        fill(k - 1, t);
        r := r and t;
      end if;
    end procedure;
  begin
    r := a;
    fill(2, r);
    y(2) <= r;
  end process;
end architecture;
