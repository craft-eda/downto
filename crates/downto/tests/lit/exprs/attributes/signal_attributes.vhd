-- Predefined attributes of signals (LRM 16.2.4) take a signal prefix;
-- 'DRIVING and 'DRIVING_VALUE an out port. Both reference tools accept
-- every one.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: 52..62 3 downto 0 : std.standard.integer range
-- CHECK-NEXT: 52..53 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 61..62 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 131..141 3 downto 0 : std.standard.integer range
-- CHECK-NEXT: 131..132 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 140..141 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 161..164 clk : std.standard.bit
-- CHECK-NEXT: 230..231 b : std.standard.boolean
-- CHECK-NEXT: 235..293 clk'event and clk'active and d(0)'stable and s'quiet(1 ns) : std.standard.boolean via implicit "and" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- CHECK-NEXT: 235..275 clk'event and clk'active and d(0)'stable : std.standard.boolean via implicit "and" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- CHECK-NEXT: 235..259 clk'event and clk'active : std.standard.boolean via implicit "and" [std.standard.boolean, std.standard.boolean] of std.standard.boolean
-- CHECK-NEXT: 235..244 clk'event : std.standard.boolean attribute event
-- CHECK-NEXT: 235..238 clk : std.standard.bit
-- CHECK-NEXT: 249..259 clk'active : std.standard.boolean attribute active
-- CHECK-NEXT: 249..252 clk : std.standard.bit
-- CHECK-NEXT: 264..275 d(0)'stable : std.standard.boolean attribute stable
-- CHECK-NEXT: 264..268 d(0) : std.standard.bit index
-- CHECK-NEXT: 264..265 d : std.standard.bit_vector
-- CHECK-NEXT: 266..267 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 280..293 s'quiet(1 ns) : std.standard.boolean attribute quiet
-- CHECK-NEXT: 280..281 s : std.standard.bit_vector
-- CHECK-NEXT: 288..292 1 ns : std.standard.time
-- CHECK-NEXT: 299..300 t : std.standard.time
-- CHECK-NEXT: 304..334 clk'last_event + s'last_active : std.standard.time via implicit "+" [std.standard.time, std.standard.time] of std.standard.time
-- CHECK-NEXT: 304..318 clk'last_event : std.standard.time attribute last_event
-- CHECK-NEXT: 304..307 clk : std.standard.bit
-- CHECK-NEXT: 321..334 s'last_active : std.standard.time attribute last_active
-- CHECK-NEXT: 321..322 s : std.standard.bit_vector
-- CHECK-NEXT: 340..341 s : std.standard.bit_vector
-- CHECK-NEXT: 345..376 s'last_value or d'delayed(2 ns) : std.standard.bit_vector via implicit "or" [std.standard.bit_vector, std.standard.bit_vector] of std.standard.bit_vector
-- CHECK-NEXT: 345..357 s'last_value : std.standard.bit_vector attribute last_value
-- CHECK-NEXT: 345..346 s : std.standard.bit_vector
-- CHECK-NEXT: 361..376 d'delayed(2 ns) : std.standard.bit_vector attribute delayed
-- CHECK-NEXT: 361..362 d : std.standard.bit_vector
-- CHECK-NEXT: 371..375 2 ns : std.standard.time
-- CHECK-NEXT: 382..383 b : std.standard.boolean
-- CHECK-NEXT: 387..396 q'driving : std.standard.boolean attribute driving
-- CHECK-NEXT: 387..388 q : std.standard.bit
-- CHECK-NEXT: 402..403 q : std.standard.bit
-- CHECK-NEXT: 407..422 q'driving_value : std.standard.bit attribute driving_value
-- CHECK-NEXT: 407..408 q : std.standard.bit
-- CHECK-NEXT: 428..429 q : std.standard.bit
-- CHECK-NEXT: 433..448 clk'transaction : std.standard.bit attribute transaction
-- CHECK-NEXT: 433..436 clk : std.standard.bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  port (clk : in bit; d : in bit_vector(3 downto 0); q : out bit);
end;
architecture a of e is
  signal s : bit_vector(3 downto 0);
begin
  process (clk) is
    variable t : time;
    variable b : boolean;
  begin
    b := clk'event and clk'active and d(0)'stable and s'quiet(1 ns);
    t := clk'last_event + s'last_active;
    s <= s'last_value or d'delayed(2 ns);
    b := q'driving;
    q <= q'driving_value;
    q <= clk'transaction;
  end process;
end;
