-- The function of a formal part is numbered with those that expressions call,
-- after each that it calls itself (DS-7, DS-11), in the port map of an instance
-- as in that of a block statement.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: subprogram 1(port 0) => a
-- CHECK-NEXT: instance i in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: subprogram 2(port 0) => b
-- CHECK: c <= subprogram 1(a) : type 0
-- CHECK-NEXT: subprogram 0: function work.p.base[std.standard.bit return std.standard.bit] return type 0 at t.vhd:{{[0-9.]+}}
-- CHECK: return value (not b) : type 1
-- CHECK-NEXT: subprogram 1: function work.p.inv[std.standard.bit return std.standard.bit] return type 0 at t.vhd:{{[0-9.]+}}
-- CHECK: return value subprogram 0(b) : type 0
-- CHECK-NEXT: subprogram 2: function work.p.same[std.standard.bit return std.standard.bit] return type 0 at t.vhd:{{[0-9.]+}}
-- CHECK: return value b
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  function base (b : bit) return bit;
  function inv (b : bit) return bit;
  function same (b : bit) return bit;
end package;
package body p is
  function base (b : bit) return bit is begin return not b; end function;
  function inv (b : bit) return bit is begin return base(b); end function;
  function same (b : bit) return bit is begin return b; end function;
end package body;
entity leaf is
  port (q : out bit);
end entity;
architecture rtl of leaf is begin end architecture;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  signal a, b, c : bit;
begin
  g : block
    port (q : out bit);
    port map (inv(q) => a);
  begin
  end block;
  i : entity work.leaf port map (same(q) => b);
  c <= inv(a);
end architecture;
