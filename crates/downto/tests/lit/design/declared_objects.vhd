-- A design entity has the constants, signals, shared variables and files its
-- architecture declares, in order, with their subtypes and initial values
-- (DS-5, LRM 6.4.2.2 to 6.4.2.5). An index range a constant declaration
-- leaves open is that of its value (LRM 5.3.2.2). A signal without a default
-- expression has no initial value here, and a file without file open
-- information none (LRM 6.4.2.3, 6.4.2.5).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 0 to 1) of type 2
-- CHECK-NEXT: type 4: work.util.word_vector array (type 1 range 0 to 2) of type 3
-- CHECK-NEXT: type 5: state_t = work.top(rtl).state_t enumeration (idle, run) range idle to run
-- CHECK-NEXT: type 6: std.standard.bit_vector array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: type 7: std.standard.integer range 0 to 15
-- CHECK-NEXT: type 8: entry_t = work.top(rtl).entry_t record (valid : type 2; count : type 7)
-- CHECK-NEXT: type 9: mem_t = work.util.mem_t protected
-- CHECK-NEXT: type 10: log_t = work.top(rtl).log_t file of type 2
-- CHECK-NEXT: type 11: character = std.standard.character enumeration (256 literals) range nul to 'ÿ'
-- CHECK-NEXT: type 12: std.standard.string array (type 0 range 1 to 9) of type 11
-- CHECK-NEXT: type 13: std.standard.file_open_kind enumeration (read_mode, write_mode, append_mode) range read_mode to append_mode
-- CHECK-NEXT: generic n : type 0 = 4 at
-- CHECK-NEXT: constant depth : type 1 = 16 at
-- CHECK-NEXT: constant table : type 4 = ("01" (0 to 1), "10" (0 to 1), "11" (0 to 1)) (0 to 2) at
-- CHECK-NEXT: signal state : type 5, unresolved at
-- CHECK-NEXT: signal data : type 6, unresolved = "1111" (3 downto 0) at
-- CHECK-NEXT: signal slot : type 8, unresolved = (valid => '0', count => 15) at
-- CHECK-NEXT: signal bus_a : type 2, resolved by work.util.wired[std.standard.bit_vector return std.standard.bit], bus at
-- CHECK-NEXT: signal reg_a : type 2, resolved by work.util.wired[std.standard.bit_vector return std.standard.bit], register = '1' at
-- CHECK-NEXT: shared variable memory : type 9 at
-- CHECK-NEXT: file log : type 10 at
-- CHECK-NEXT: file trace : type 10, open "trace.bin" (1 to 9) in write_mode at
-- FILE: t.vhd
package util is
  type word_vector is array (natural range <>) of bit_vector;
  function wired (v : bit_vector) return bit;
  type mem_t is protected
    procedure clear;
  end protected;
end package;
package body util is
  function wired (v : bit_vector) return bit is
  begin
    return '1';
  end function;
  type mem_t is protected body
    procedure clear is
    begin
    end procedure;
  end protected body;
end package body;
use work.util.all;
entity top is
  generic (
    n : positive := 4);
end entity;
architecture rtl of top is
  constant depth : natural := 2 ** n;
  constant table : word_vector := ("01", "10", "11");
  type state_t is (idle, run);
  type entry_t is record
    valid : bit;
    count : natural range 0 to depth - 1;
  end record;
  signal state : state_t;
  signal data : bit_vector(n - 1 downto 0) := (others => '1');
  signal slot : entry_t := (valid => '0', count => depth - 1);
  signal bus_a : wired bit bus;
  signal reg_a : wired bit register := '1';
  shared variable memory : mem_t;
  type log_t is file of bit;
  file log : log_t;
  file trace : log_t open write_mode is "trace.bin";
begin
end architecture;
