-- The names `all` stands for have the signals read in the subprograms that the
-- process calls, directly or through others (DS-8, LRM 4.3, 11.3). Where what
-- one reads is not known, an unknown stands after the names.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown [[U:[0-9]+]]: what else the process is sensitive to: unsupported, DT0600 at
-- CHECK: process known in block 0: process on c, s, a, b at
-- CHECK: process indexed in block 0: process on v(1), v, i at
-- CHECK: process outside in block 0: process on a, unknown [[U]] at
-- CHECK: warning[DT0600]: what else the process is sensitive to is read in a subprogram whose signals are not known here (in work.top(rtl))
-- FILE: t.vhd
package other is
  procedure fp (x : in bit);
  attribute foreign of fp : procedure is "fp";
end package;
entity top is
  port (a, b, c : in bit; v : in bit_vector(0 to 3); y : out bit_vector(0 to 3));
end entity;
architecture rtl of top is
  signal s : bit;
  signal i : natural range 0 to 3;
  impure function f return bit is begin return a and b; end function;
  impure function g return bit is begin return s or f; end function;
  impure function h return bit is
    alias z : bit is v(1);
  begin
    return z or v(i);
  end function;
begin
  known : process (all) begin y(0) <= c and g; end process;
  indexed : process (all) begin y(1) <= h; end process;
  outside : process (all) begin work.other.fp(a); end process;
end architecture;
