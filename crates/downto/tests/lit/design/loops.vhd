-- Loops: without an end, with a condition, and over a range, whose
-- parameter has the base type of the range (DS-9, LRM 10.10). A next or exit
-- statement counts the loops outward to the one it is of (LRM 10.11, 10.12).
-- A loop parameter hides one of the same name around it (LRM 12.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p in block 0: process on list k at
-- CHECK-NEXT: variable j : type 8 at
-- CHECK-NEXT: variable w : type 9 at
-- CHECK-NEXT: loop
-- CHECK-NEXT: exit 0
-- CHECK-NEXT: while (j < k) : type 10 loop
-- CHECK-NEXT: next 0 when (b = '1') : type 10
-- CHECK-NEXT: j := (j + 1) : type 12
-- CHECK-NEXT: outer: for i : type 12 in 3 downto 0 loop at
-- CHECK-NEXT: w((i + 1)) := v(i)
-- CHECK-NEXT: inner: for i : type 12 in 1 to 4 loop at
-- CHECK-NEXT: next 1 when (w(i) = '1') : type 10
-- CHECK-NEXT: exit 0 when (i = 3) : type 10
-- CHECK-NEXT: lone: loop
-- CHECK-NEXT: exit 0
-- CHECK-NEXT: exit 2
-- CHECK-NEXT: next 1
-- CHECK-NEXT: next 0
-- CHECK-NEXT: for i : type 12 in 0 to 3 loop at
-- CHECK-NEXT: w((i + 1)) := '0'
-- CHECK-NEXT: for c : type 13 in red to blue loop at
-- CHECK-NEXT: null
-- CHECK-NEXT: for c : type 13 in red to green loop at
-- CHECK-NEXT: null
-- CHECK-NEXT: for c : type 13 in green to blue loop at
-- CHECK-NEXT: j := type 14'pos(c) : type 12
-- CHECK-NEXT: for i : type 12 in 2 to k loop at
-- CHECK-NEXT: j := i
-- CHECK-NEXT: for i : type 12 in k downto (j + 1) loop at
-- CHECK-NEXT: j := i
-- CHECK-NEXT: for i : type 12 in 3 to 2 loop at
-- CHECK-NEXT: j := i
-- CHECK-NEXT: for i : type 12 in 0 to 3 loop at
-- CHECK-NEXT: b <= m(1, i)
-- CHECK-NEXT: for i : type 12 in open_v'range(1) loop at
-- CHECK-NEXT: b <= open_v(i)
-- CHECK-NEXT: for i : type 12 in open_v'reverse_range(1) loop at
-- CHECK-NEXT: b <= open_v(i)
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: an index range of port open_v is open, and no actual gives it (LRM 5.3.2.2, 14.2) (in work.top(rtl))
-- FILE: t.vhd
entity top is
  generic (n : positive := 4);
  port (v : in bit_vector(n - 1 downto 0); k : in natural; open_v : in bit_vector);
end entity;
architecture rtl of top is
  type colour is (red, green, blue);
  subtype warm is colour range red to green;
  type matrix is array (1 to 2, 0 to 3) of bit;
  signal b : bit;
  signal m : matrix;
begin
  p : process (k)
    variable j : integer;
    variable w : bit_vector(1 to n);
  begin
    loop
      exit;
    end loop;
    while j < k loop
      next when b = '1';
      j := j + 1;
    end loop;
    outer : for i in v'range loop
      w(i + 1) := v(i);
      inner : for i in w'range loop
        next outer when w(i) = '1';
        exit inner when i = 3;
        lone : loop
          exit;
          exit outer;
          next inner;
        end loop;
      end loop;
      next outer;
    end loop;
    for i in v'reverse_range loop
      w(i + 1) := '0';
    end loop;
    for c in colour loop
      null;
    end loop;
    for c in warm loop
      null;
    end loop;
    for c in colour range green to blue loop
      j := colour'pos(c);
    end loop;
    for i in natural range 2 to k loop
      j := i;
    end loop;
    for i in k downto j + 1 loop
      j := i;
    end loop;
    for i in 3 to 2 loop
      j := i;
    end loop;
    for i in m'range(2) loop
      b <= m(1, i);
    end loop;
    for i in open_v'range loop
      b <= open_v(i);
    end loop;
    for i in open_v'reverse_range(1) loop
      b <= open_v(i);
    end loop;
  end process;
end architecture;
