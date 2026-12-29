-- With `all` a process waits for the signals that the subprograms it calls read
-- (WS-5, LRM 4.3, 11.3), so it is combinational: directly, through another
-- subprogram, by an operator, by the condition operator of a condition, in a
-- procedure, and with an index that depends on the call.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: refused
-- CHECK: sources of y: item 0, item 1, item 2, item 3, item 4, item 5; unresolved
-- CHECK-NOT: DT0700
-- FILE: t.vhd
package types is
  type rec is record f : bit; end record;
end package;
entity top is
  port (r : in work.types.rec; a, b, c : in bit; w : in bit_vector(0 to 3); v : in bit_vector(0 to 1); y : out bit_vector(0 to 5));
end entity;
architecture rtl of top is
  impure function direct return bit is begin return a and b; end function;
  impure function through return bit is begin return direct xor c; end function;
  impure function "not"(x : bit) return bit is begin return x xor c; end function;
  procedure reads(variable r : out bit) is begin r := a or through; end procedure;
  impure function by_length(p : bit_vector) return bit is begin return w(p'length); end function;
  impure function "??"(x : work.types.rec) return boolean is begin return x.f = c; end function;
begin
  process (all) begin y(0) <= direct; end process;
  process (all) begin y(1) <= through; end process;
  process (all) begin y(2) <= not b; end process;
  process (all)
    variable r : bit;
  begin
    reads(r);
    y(3) <= r;
  end process;
  process (all) begin y(4) <= by_length(v); end process;
  process (all) begin if r then y(5) <= a; else y(5) <= b; end if; end process;
end architecture;
