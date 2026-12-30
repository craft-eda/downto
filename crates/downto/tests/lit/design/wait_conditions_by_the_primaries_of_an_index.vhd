-- The primaries of an index decide whether it is static, not what they name
-- further on (LRM 9.4.3). A conversion or qualified expression with a locally
-- static subtype and operand is a locally static primary, whatever the bounds of
-- the subtype name, and so is a locally static expression in parentheses (9.4.2
-- i to k). An operator only has to denote a pure function, also one that the
-- subprogram declares. A constant, a function that is called and a subtype whose
-- bounds have such a constant are elaborated by the call (14.6), and an impure
-- operator is not static: the longest static prefix ends before these (8.1).
-- Whether a subtype that is locally static by a constant of the call is globally
-- static too is not said, so there the result is not known.
-- RUN: downto design --top work.e t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: wait on v(3) until (v(3) = '1')
-- CHECK: wait on v(3) until (v(3) = '1')
-- CHECK: wait on v(3) until (v(3) = '1')
-- CHECK: wait on v(3) until (v(3) = '1')
-- CHECK: wait on v(4) until (v(4) = '1')
-- CHECK: wait on v until (v(3) = '1')
-- CHECK: wait on v until (v(3) = '1')
-- CHECK: wait on v until (v(4) = '1')
-- CHECK: wait on v until (v(3) = '1')
-- CHECK: wait on v until (v(4) = '1')
-- CHECK: wait on unknown {{[0-9]+}} until (v(1) = '1')
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  generic (n : natural := 1);
end entity;
architecture x of e is
  signal v : bit_vector(0 to 7);
begin
  p : process
    procedure q is
      constant k : natural := 2;
      subtype ir is natural range 0 to k;
      subtype jr is natural range 0 to k + n;
      function "-" (a, b : integer) return integer is begin return a + b; end function;
      impure function "/" (a, b : integer) return integer is begin return a + b; end function;
      function f (a : integer) return integer is begin return a; end function;
    begin
      wait until v(ir(2) + n) = '1'; -- converted
      wait until v(ir'(k) + n) = '1'; -- qualified
      wait until v((k) + n) = '1'; -- enclosed
      wait until v(ir'high + n) = '1'; -- attributed
      wait until v(3 - n) = '1'; -- operator
      wait until v(k + n) = '1'; -- operand
      wait until v(jr(2) + n) = '1'; -- open_mark
      wait until v(3 / n) = '1'; -- impure_operator
      wait until v(f(3)) = '1'; -- called
      wait until v("-"(3, n)) = '1'; -- called_operator
      wait until v(ir(n)) = '1'; -- not_known
    end procedure;
  begin
    q;
    wait;
  end process;
end architecture;
