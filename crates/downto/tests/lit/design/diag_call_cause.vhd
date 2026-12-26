-- A call that reads a package instance of a subprogram which depends on the
-- call stops with a warning of its own (DT0470), so what depends on it is
-- unsupported. The error in `wrong`, in a branch the call does not take, is
-- no reason for it (DS-12, LRM 14.6).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: unknown 0: the subtype of signal s: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of signal s is not evaluated (local-instance) (in work.leaf(rtl))
-- CHECK-NEXT: generic n : type 0 = 2 at
-- CHECK-NEXT: signal s : unknown 0, unresolved at
-- CHECK: warning[DT0470]: k is read, but it is of a package instance declared in a subprogram
-- FILE: t.vhd
package other is
  constant wrong : natural := missing;
end package;
package g is
  generic (w : natural);
  constant k : natural := w + 1;
end package;
package calls is
  function next_of (x : natural) return natural;
end package;
package body calls is
  function next_of (x : natural) return natural is
    package q is new work.g generic map (w => x);
  begin
    if x > 100 then
      return work.other.wrong;
    end if;
    return q.k;
  end function;
end package body;
entity leaf is
  generic (n : natural);
end entity;
architecture rtl of leaf is
  signal s : bit_vector(work.calls.next_of(n) to 9);
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.leaf generic map (n => 2);
end architecture;
