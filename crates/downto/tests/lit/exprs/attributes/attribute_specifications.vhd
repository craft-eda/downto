-- Attribute specifications with signatures, others and all, and the
-- attribute names that read them (LRM 7.2, 8.6). GHDL accepts this;
-- NVC 1.23.1 rejects the attribute name with a signature prefix, which
-- LRM 8.6 allows.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: 92..96 "A1" : std.standard.string
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 278..279 x : std.standard.integer
-- CHECK-NEXT: 344..345 x : std.standard.bit
-- CHECK-NEXT: 401..402 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 468..469 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 526..527 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 563..567 true : std.standard.boolean via std.standard.true
-- CHECK-NEXT: 608..613 false : std.standard.boolean via std.standard.false
-- CHECK-NEXT: 656..657 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 667..668 t : std.standard.bit
-- CHECK-NEXT: 672..675 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 681..738 s'keep and f [integer return integer]'latency = k'latency : std.standard.boolean via implicit "and" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- CHECK-NEXT: 681..687 s'keep : std.standard.boolean attribute keep
-- CHECK-NEXT: 692..738 f [integer return integer]'latency = k'latency : std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 692..726 f [integer return integer]'latency : std.standard.integer attribute latency
-- CHECK-NEXT: 729..738 k'latency : std.standard.integer attribute latency
-- CHECK-NEXT: 744..747 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (d : in bit);
  attribute pin : string;
  attribute pin of d : signal is "A1";
end;
architecture a of e is
  type state is (idle, run);
  attribute keep : boolean;
  attribute latency : natural;
  function f (x : integer) return integer is
  begin
    return x;
  end;
  function f (x : bit) return bit is
  begin
    return x;
  end;
  signal s, t : bit;
  constant k : natural := 1;
  attribute latency of f [integer return integer] : function is 2;
  attribute latency of run [return state] : literal is 1;
  attribute keep of s : signal is true;
  attribute keep of others : signal is false;
  attribute latency of all : constant is 0;
begin
  t <= '1' when s'keep and f [integer return integer]'latency = k'latency else '0';
end;
