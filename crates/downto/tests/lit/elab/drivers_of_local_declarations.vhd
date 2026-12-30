-- A process has the drivers of the assignments in the procedures it declares
-- (LRM 14.7.2), each for the longest static prefix of the target, which can go
-- by a constant, a subtype or an alias that the procedure declares (8.1, 9.4.2,
-- 6.6.2). A constant that the call elaborates ends the prefix (9.4.3).
-- RUN: downto elab --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: p: process
-- CHECK-NEXT: drives s(2)
-- CHECK-NEXT: drives t(2)
-- CHECK-NEXT: drives u(4)
-- CHECK-NEXT: drives v
-- CHECK-NEXT: drives w(5)
-- CHECK-NOT: drives
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  generic (n : natural := 3);
end entity;
architecture x of e is
  signal s, t, u, v, w : bit_vector(0 to 7);
begin
  p : process
    procedure by_constant is
      constant k : natural := 2;
    begin
      s(k) <= '1';
    end procedure;
    procedure by_slice is
      alias z : bit_vector(3 downto 0) is t(2 to 5);
    begin
      z(3) <= '1';
    end procedure;
    procedure by_length is
      subtype st is bit_vector(0 to n);
    begin
      u(st'length) <= '1';
    end procedure;
    procedure by_generic is
      constant k : natural := n;
    begin
      v(k) <= '1';
    end procedure;
    procedure by_element is
      alias z : bit is w(5);
    begin
      z <= '1';
    end procedure;
  begin
    by_constant;
    by_slice;
    by_length;
    by_generic;
    by_element;
    wait;
  end process;
end architecture;
