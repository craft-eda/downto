-- What a type or a subprogram that a binding indication itself gives to a
-- generic denotes is not elaborated, so it is unknown with what is made of it
-- (DS-3, DS-12, LRM 6.5.7.2, 7.3.2.1).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: unknown 0: what generic type t denotes: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what generic type t denotes is not elaborated (in work.leaf(rtl))
-- CHECK-NEXT: unknown 1: what generic subprogram f denotes: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what generic subprogram f denotes is not elaborated (in work.leaf(rtl))
-- CHECK-NEXT: unknown 2: the subtype of port d: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of port d is not evaluated (generic) (in work.leaf(rtl))
-- CHECK-NEXT: generic t : type is unknown 0 at
-- CHECK-NEXT: generic f : subprogram is unknown 1 at
-- CHECK-NEXT: port d : in unknown 2, resolution unknown 2 at
-- CHECK: unit 1: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: signal s : type 0, unresolved at
-- CHECK-NEXT: instance u in block 0: unit 0 [component work.top(rtl).c] at
-- CHECK-NEXT: port 0 => s
-- FILE: t.vhd
entity leaf is
  generic (type t; function f (x : t) return t);
  port (d : in t);
end entity;
architecture rtl of leaf is begin end architecture;
entity top is end entity;
architecture rtl of top is
  component c is
    port (d : in bit);
  end component;
  function g (x : bit) return bit is begin return x; end function;
  for u : c use entity work.leaf generic map (t => bit, f => g) port map (d => d);
  signal s : bit;
begin
  u : c port map (d => s);
end architecture;
