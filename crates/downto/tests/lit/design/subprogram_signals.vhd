-- A signal parameter stands for the signal of the call, with its attributes,
-- drivers and waits (DS-10, LRM 4.2.2.3, 10.2, 10.5.2). A procedure of a process
-- and an impure function name signals around them (LRM 4.3). A loop that runs as
-- often as an argument says makes the value of the argument part of the call
-- shape, and a return statement of a procedure has no value (LRM 10.13).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 1 range 3 downto 0) of type 0
-- CHECK-NEXT: type 3: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 4: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 5: std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 6: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 7: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 8: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 9: std.standard.time physical (fs = 1, ps = 1000, ns = 1000000, us = 1000000000, ms = 1000000000000, sec = 1000000000000000, min = 60000000000000000, hr = 3600000000000000000) range -9223372036854775808 fs to 9223372036854775807 fs
-- CHECK-NEXT: type 10: std.standard.bit_vector array (type 1 range 0 to 3) of type 0
-- CHECK-NEXT: type 11: std.standard.bit_vector array (type 1 range 2 downto 0) of type 0
-- CHECK-NEXT: port clk : in type 0, unresolved at
-- CHECK-NEXT: port data : in type 2, unresolved at
-- CHECK-NEXT: port ack : in type 0, unresolved at
-- CHECK-NEXT: port req : out type 0, unresolved at
-- CHECK-NEXT: signal shift : type 2, unresolved at
-- CHECK-NEXT: signal busy : type 0, unresolved at
-- CHECK-NEXT: signal wire : type 0, unresolved at
-- CHECK-NEXT: process in block 0: call on clk, data(0), wire at
-- CHECK-NEXT: call subprogram 0(clk, data(0), wire)
-- CHECK-NEXT: process in block 0: process on list clk at
-- CHECK-NEXT: if subprogram 1() : type 3
-- CHECK-NEXT: call subprogram 2()
-- CHECK-NEXT: else
-- CHECK-NEXT: call subprogram 3(shift)
-- CHECK-NEXT: process in block 0: process at
-- CHECK-NEXT: call subprogram 4(req, ack, 2)
-- CHECK-NEXT: call subprogram 5(req, ack, 3)
-- CHECK-NEXT: wait
-- CHECK-NEXT: subprogram 0: procedure work.top(rtl).register_bit[std.standard.bit, std.standard.bit, std.standard.bit] in block 0 at
-- CHECK-NEXT: parameter c : signal in type 0 at
-- CHECK-NEXT: parameter d : signal in type 0 at
-- CHECK-NEXT: parameter q : signal out type 0 at
-- CHECK-NEXT: if (c'event and (c = '1')) : type 8
-- CHECK-NEXT: q <= d after 1000000 fs
-- CHECK-NEXT: subprogram 1: impure function work.top(rtl).idle[return std.standard.boolean] return type 3 in block 0 at
-- CHECK-NEXT: return value ((busy = '0') and (data /= "0000" (0 to 3))) : type 8
-- CHECK-NEXT: subprogram 2: procedure work.top(rtl).<unlabelled 0>.load[] in process 1 at
-- CHECK-NEXT: shift <= data
-- CHECK-NEXT: busy <= '1'
-- CHECK-NEXT: subprogram 3: procedure work.top(rtl).rotate[std.standard.bit_vector] in block 0 at
-- CHECK-NEXT: parameter x : signal inout type 2 at
-- CHECK-NEXT: x <= (x(2 downto 0) & x(3)) as type 2
-- CHECK-NEXT: subprogram 4: procedure work.top(rtl).<unlabelled 1>.handshake[std.standard.bit, std.standard.bit, std.standard.integer] in process 2 at
-- CHECK-NEXT: parameter r : signal out type 0 at
-- CHECK-NEXT: parameter a : signal in type 0 at
-- CHECK-NEXT: parameter turns : constant in type 6 = 2 at
-- CHECK-NEXT: for k : type 7 in 1 to 2 loop at
-- CHECK-NEXT: r <= '1'
-- CHECK-NEXT: wait on a until (a = '1') : type 8 for 10000000 fs
-- CHECK-NEXT: next 0 when (a = '0') : type 8
-- CHECK-NEXT: r <= '0'
-- CHECK-NEXT: wait on a
-- CHECK-NEXT: if (k = 2) : type 8
-- CHECK-NEXT: return
-- CHECK-NEXT: subprogram 5: procedure work.top(rtl).<unlabelled 1>.handshake[std.standard.bit, std.standard.bit, std.standard.integer] in process 2 at
-- CHECK-NEXT: parameter r : signal out type 0 at
-- CHECK-NEXT: parameter a : signal in type 0 at
-- CHECK-NEXT: parameter turns : constant in type 6 = 3 at
-- CHECK-NEXT: for k : type 7 in 1 to 3 loop at
-- CHECK-NEXT: r <= '1'
-- CHECK-NEXT: wait on a until (a = '1') : type 8 for 10000000 fs
-- CHECK-NEXT: next 0 when (a = '0') : type 8
-- CHECK-NEXT: r <= '0'
-- CHECK-NEXT: wait on a
-- CHECK-NEXT: if (k = 2) : type 8
-- CHECK-NEXT: return
-- FILE: t.vhd
entity top is
  port (clk : in bit; data : in bit_vector(3 downto 0); ack : in bit; req : out bit);
end entity;
architecture rtl of top is
  signal shift : bit_vector(3 downto 0);
  signal busy, wire : bit;
  impure function idle return boolean is
  begin
    return busy = '0' and data /= "0000";
  end function;
  procedure register_bit(signal c : in bit; signal d : in bit; signal q : out bit) is
  begin
    if c'event and c = '1' then
      q <= d after 1 ns;
    end if;
  end procedure;
  procedure rotate(signal x : inout bit_vector) is
  begin
    x <= x(x'high - 1 downto 0) & x(x'high);
  end procedure;
begin
  register_bit(clk, data(0), wire);
  process (clk) is
    procedure load is
    begin
      shift <= data;
      busy <= '1';
    end procedure;
  begin
    if idle then
      load;
    else
      rotate(shift);
    end if;
  end process;
  process is
    procedure handshake(signal r : out bit; signal a : in bit; turns : positive) is
    begin
      for k in 1 to turns loop
        r <= '1';
        wait until a = '1' for 10 ns;
        next when a = '0';
        r <= '0';
        wait on a;
        if k = 2 then
          return;
        end if;
      end loop;
    end procedure;
  begin
    handshake(req, ack, 2);
    handshake(req, ack, 3);
    wait;
  end process;
end architecture;
