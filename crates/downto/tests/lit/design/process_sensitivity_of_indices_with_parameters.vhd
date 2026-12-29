-- A parameter and an object that a subprogram declares are elaborated at each
-- call (LRM 14.6), so an index with an attribute of one is not the same in
-- every call, and the longest static prefix of w is w (LRM 8.1, 10.2, 11.3):
-- in a subprogram of the process or outside it. The length of a parameter with
-- a locally static subtype is the same in every call, and so is that of an
-- object of the process.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: unknown
-- CHECK: process inner in block 0: process on v, w at
-- CHECK: process outside in block 0: process on v, w at
-- CHECK: process deep in block 0: process on v, w at
-- CHECK: process fixed in block 0: process on v, w(2) at
-- CHECK: process of_generic in block 0: process on v, w at
-- CHECK: process object in block 0: process on w(2) at
-- CHECK-NOT: DT0600
-- FILE: t.vhd
entity top is generic (g : integer := 2); port (w : in bit_vector(0 to 3); v : in bit_vector(0 to 1); y : out bit_vector(0 to 9)); end entity;
architecture rtl of top is
  function idf(i : integer) return integer is begin return i; end function;
  impure function outer(p : bit_vector) return bit is begin return w(p'length); end function;
begin
  inner : process (all)
    impure function f(p : bit_vector) return bit is begin return w(p'length); end function;
  begin y(0) <= f(v); end process;
  outside : process (all) begin y(1) <= outer(v); end process;
  deep : process (all)
    impure function f(p : bit_vector) return bit is begin return w(idf(p'length) to idf(p'length))(idf(p'high)); end function;
  begin y(2) <= f(v); end process;
  fixed : process (all)
    impure function f(p : bit_vector(0 to 1)) return bit is begin return w(p'length); end function;
  begin y(3) <= f(v); end process;
  of_generic : process (all)
    impure function f(p : bit_vector(1 to g)) return bit is
      variable x : bit_vector(1 to g); begin return w(p'length) xor w(x'length); end function;
  begin y(4) <= f(v); end process;
  object : process (all)
    variable x : bit_vector(1 to g);
  begin y(5) <= w(x'length); end process;
end architecture;
