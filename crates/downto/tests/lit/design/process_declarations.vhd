-- The declarative part of a process: its variables with their initial
-- values, constants, files and types, listed under the process. It is
-- elaborated once for the process, so an initial value or a constant that
-- reads a signal or a variable is an expression (DS-5, DS-8, LRM 6.4.2.2,
-- 6.4.2.4, 11.3, 14.5.5). An alias stands for what it names.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 2 range 3 downto 0) of type 1
-- CHECK-NEXT: type 4: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 2 range 0 to 3) of type 1
-- CHECK-NEXT: type 6: index = std.standard.integer range 0 to 3
-- CHECK-NEXT: type 7: states = work.top(rtl).p.states enumeration (idle, run) range idle to run
-- CHECK-NEXT: type 8: pair = work.top(rtl).p.pair record (at : type 6; state : type 7)
-- CHECK-NEXT: type 9: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 10: std.standard.bit_vector array (type 2 range <>) of type 1
-- CHECK-NEXT: type 11: bit_vector = std.standard.bit_vector array (type 2 range <>) of type 1
-- CHECK-NEXT: type 12: character = std.standard.character enumeration (256 literals) range nul to 'ÿ'
-- CHECK-NEXT: type 13: string = std.standard.string array (type 0 range <>) of type 12
-- CHECK-NEXT: type 14: text = std.textio.text file of type 13
-- CHECK-NEXT: type 15: std.standard.string array (type 0 range 1 to 7) of type 12
-- CHECK-NEXT: type 16: std.standard.file_open_kind enumeration (read_mode, write_mode, append_mode) range read_mode to append_mode
-- CHECK-NEXT: type 17: std.standard.bit_vector array (type 2 range 3 downto 2) of type 1
-- CHECK-NEXT: type 18: std.standard.bit_vector array (type 2 range 1 downto 0) of type 1
-- CHECK-NEXT: type 19: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 20: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: unknown 0: the subtype of variable l: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of variable l is of an access type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: generic width : type 0 = 4 at
-- CHECK-NEXT: port clk : in type 1, unresolved at
-- CHECK-NEXT: port d : in type 3, unresolved at
-- CHECK-NEXT: signal s : type 4, unresolved = 3 at
-- CHECK-NEXT: process p in block 0: process on list clk at
-- CHECK-NEXT: constant last : type 2 = 3 at
-- CHECK-NEXT: variable plain : type 5 at
-- CHECK-NEXT: variable count : type 6 = 3 at
-- CHECK-NEXT: variable state : type 7 = run at
-- CHECK-NEXT: variable both : type 8 = (at => 2, state => run) at
-- CHECK-NEXT: variable copy : type 8 = both at
-- CHECK-NEXT: constant seen : type 4 = (s + 1) at
-- CHECK-NEXT: constant taken : type 3 = d at
-- CHECK-NEXT: constant part : type 11 = d(s downto 0) at
-- CHECK-NEXT: variable later : type 4 = seen at
-- CHECK-NEXT: file log : type 14, open "log.txt" (1 to 7) in write_mode at
-- CHECK-NEXT: file other : type 14 at
-- CHECK-NEXT: variable l : unknown 0 at
-- CHECK-NEXT: plain(0) := d(3 downto 2) as type 18(1)
-- CHECK-NEXT: count := both.at
-- CHECK-NEXT: both.at := later
-- CHECK-NEXT: process in block 0: process at
-- CHECK-NEXT: variable count : type 19 at
-- CHECK-NEXT: count := (not count) : type 20
-- CHECK-NEXT: wait
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: the subtype of variable l is of an access type, which is not lowered (in work.top(rtl))
-- FILE: t.vhd
use std.textio.all;
entity top is
  generic (width : positive := 4);
  port (clk : in bit; d : in bit_vector(width - 1 downto 0));
end entity;
architecture rtl of top is
  signal s : integer := 3;
begin
  p : process (clk)
    constant last : natural := width - 1;
    subtype index is natural range 0 to last;
    type states is (idle, run);
    type pair is record
      at : index;
      state : states;
    end record;
    variable plain : bit_vector(index);
    variable count : index := last;
    variable state : states := run;
    variable both : pair := (at => 2, state => run);
    variable copy : pair := both;
    constant seen : integer := s + 1;
    constant taken : bit_vector := d;
    constant part : bit_vector := d(s downto 0);
    variable later : integer := seen;
    file log : text open write_mode is "log.txt";
    file other : text;
    alias low : bit is plain(0);
    alias upper : bit_vector(1 downto 0) is d(last downto last - 1);
    variable l : line;
  begin
    low := upper(1);
    count := both.at;
    both.at := later;
  end process;
  process
    variable count : boolean;
  begin
    count := not count;
    wait;
  end process;
end architecture;
