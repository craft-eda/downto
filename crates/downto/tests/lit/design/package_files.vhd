-- A file a package of the architecture declares has its open information
-- (DS-5, LRM 6.4.2.5).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: character = std.standard.character enumeration (256 literals) range nul to 'ÿ'
-- CHECK-NEXT: type 2: string = std.standard.string array (type 0 range <>) of type 1
-- CHECK-NEXT: type 3: text_t = work.logs.text_t file of type 2
-- CHECK-NEXT: type 4: std.standard.string array (type 0 range 1 to 6) of type 1
-- CHECK-NEXT: type 5: std.standard.file_open_kind enumeration (read_mode, write_mode, append_mode) range read_mode to append_mode
-- CHECK-NEXT: type 6: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: file trace of work.top(rtl).local : type 3, open "in.txt" (1 to 6) in read_mode at
-- CHECK-NEXT: signal ready of work.top(rtl).local : type 6, unresolved = '1' at
-- FILE: t.vhd
package logs is
  type text_t is file of string;
end package;
entity top is
end entity;
architecture rtl of top is
  package local is
    file trace : work.logs.text_t open read_mode is "in.txt";
    signal ready : bit := '1';
  end package;
begin
end architecture;
