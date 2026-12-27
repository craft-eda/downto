-- Subprograms of a process name the process as their place and use its
-- variables and constants (DS-10, LRM 11.3). The initial value of a local
-- object that reads a parameter is an expression (DS-5, LRM 14.6), a file
-- parameter has no mode (LRM 4.2.2.1), and the procedures of STD.TEXTIO have
-- the attribute FOREIGN in place of a body (LRM 20.1).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 1 range 3 downto 0) of type 0
-- CHECK-NEXT: type 3: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 4: character = std.standard.character enumeration (256 literals) range nul to 'ÿ'
-- CHECK-NEXT: type 5: string = std.standard.string array (type 3 range <>) of type 4
-- CHECK-NEXT: type 6: text = std.textio.text file of type 5
-- CHECK-NEXT: type 7: std.standard.string array (type 3 range 1 to 5) of type 4
-- CHECK-NEXT: type 8: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 9: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 10: std.standard.string array (type 3 range <>) of type 4
-- CHECK-NEXT: type 11: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 12: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 13: std.standard.string array (type 3 range 1 to 6) of type 4
-- CHECK-NEXT: type 14: std.standard.string array (type 3 range 1 to 11) of type 4
-- CHECK-NEXT: type 15: std.standard.severity_level enumeration (note, warning, error, failure) range note to failure
-- CHECK-NEXT: type 16: std.textio.side enumeration (right, left) range right to left
-- CHECK-NEXT: type 17: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 18: side = std.textio.side enumeration (right, left) range right to left
-- CHECK-NEXT: type 19: width = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: unknown 0: the subtype of variable l: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of variable l is of an access type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 1: the subtype of variable l: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of variable l is of an access type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 2: the subtype of parameter l: unsupported, DT0600 at <std>/textio.vhd:{{[0-9.]+}}: the subtype of parameter l is of an access type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 3: the subtype of parameter l: unsupported, DT0600 at <std>/textio.vhd:{{[0-9.]+}}: the subtype of parameter l is of an access type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 4: the subtype of parameter l: unsupported, DT0600 at <std>/textio.vhd:{{[0-9.]+}}: the subtype of parameter l is of an access type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: port clk : in type 0, unresolved at
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: signal total : type 1, unresolved at
-- CHECK-NEXT: process watch in block 0: process on list clk at
-- CHECK-NEXT: constant limit : type 1 = 8 at
-- CHECK-NEXT: variable seen : type 1 = 0 at
-- CHECK-NEXT: file log : type 6 at
-- CHECK-NEXT: call subprogram 0()
-- CHECK-NEXT: call subprogram 3("tally" (1 to 5), log, false)
-- CHECK-NEXT: call subprogram 5(type 9'image(seen), log, true)
-- CHECK-NEXT: total <= subprogram 6(seen) : type 1
-- CHECK-NEXT: subprogram 0: procedure work.top(rtl).watch.tally[] in process 0 at
-- CHECK-NEXT: scan: for i : type 11 in 3 downto 0 loop at
-- CHECK-NEXT: case v(i)
-- CHECK-NEXT: when '1'
-- CHECK-NEXT: seen := (seen + 1) : type 11
-- CHECK-NEXT: when others
-- CHECK-NEXT: next 0
-- CHECK-NEXT: exit 0 when (seen = 8) : type 8
-- CHECK-NEXT: null
-- CHECK-NEXT: subprogram 1: procedure std.textio.write[std.textio.line, std.standard.string, std.textio.side, std.standard.integer] at
-- CHECK-NEXT: parameter l : variable inout unknown 2 at
-- CHECK-NEXT: parameter value : constant in type 7 at
-- CHECK-NEXT: parameter justified : constant in type 18 at
-- CHECK-NEXT: parameter field : constant in type 19 at
-- CHECK-NEXT: foreign "downto:intrinsic std.textio.write [line, string, side, width]"
-- CHECK-NEXT: subprogram 2: procedure std.textio.writeline[std.textio.text, std.textio.line] at
-- CHECK-NEXT: parameter f : file type 6 at
-- CHECK-NEXT: parameter l : variable inout unknown 3 at
-- CHECK-NEXT: foreign "downto:intrinsic std.textio.writeline [text, line]"
-- CHECK-NEXT: subprogram 3: procedure work.top(rtl).watch.note[std.standard.string, std.textio.text, std.standard.boolean] in process 0 at
-- CHECK-NEXT: parameter what : constant in type 7 at
-- CHECK-NEXT: parameter f : file type 6 at
-- CHECK-NEXT: parameter once : constant in type 12 at
-- CHECK-NEXT: variable l : unknown 0 at
-- CHECK-NEXT: constant prefix : type 14 = ("note: " (1 to 6) & what) at
-- CHECK-NEXT: assert (not once) : type 8 report prefix severity note
-- CHECK-NEXT: call subprogram 1(l, what, right, 0)
-- CHECK-NEXT: call subprogram 2(f, l)
-- CHECK-NEXT: subprogram 4: procedure std.textio.write[std.textio.line, std.standard.string, std.textio.side, std.standard.integer] at
-- CHECK-NEXT: parameter l : variable inout unknown 4 at
-- CHECK-NEXT: parameter value : constant in type 5 at
-- CHECK-NEXT: parameter justified : constant in type 18 at
-- CHECK-NEXT: parameter field : constant in type 19 at
-- CHECK-NEXT: foreign "downto:intrinsic std.textio.write [line, string, side, width]"
-- CHECK-NEXT: subprogram 5: procedure work.top(rtl).watch.note[std.standard.string, std.textio.text, std.standard.boolean] in process 0 at
-- CHECK-NEXT: parameter what : constant in type 5 at
-- CHECK-NEXT: parameter f : file type 6 at
-- CHECK-NEXT: parameter once : constant in type 12 at
-- CHECK-NEXT: variable l : unknown 1 at
-- CHECK-NEXT: constant prefix : type 5 = ("note: " (1 to 6) & what) at
-- CHECK-NEXT: assert (not once) : type 8 report prefix severity note
-- CHECK-NEXT: call subprogram 4(l, what, right, 0)
-- CHECK-NEXT: call subprogram 2(f, l)
-- CHECK-NEXT: subprogram 6: function work.top(rtl).watch.clamp[std.standard.integer return std.standard.integer] return type 1 in process 0 at
-- CHECK-NEXT: parameter x : constant in type 1 at
-- CHECK-NEXT: constant half : type 1 = 4 at
-- CHECK-NEXT: return value minimum(x, 4) : type 11
-- CHECK: <std>/textio.vhd:{{[0-9.]+}}: warning[DT0600]: the subtype of parameter l is of an access type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: <std>/textio.vhd:{{[0-9.]+}}: warning[DT0600]: the subtype of parameter l is of an access type, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the subtype of variable l is of an access type, which is not lowered (in work.top(rtl))
-- FILE: t.vhd
use std.textio.all;
entity top is
  port (clk : in bit; v : in bit_vector(3 downto 0));
end entity;
architecture rtl of top is
  signal total : natural;
begin
  watch : process (clk)
    constant limit : natural := v'length * 2;
    variable seen : natural := 0;
    file log : text;
    function clamp(x : natural) return natural is
      constant half : natural := limit / 2;
    begin
      return minimum(x, half);
    end function;
    procedure note(what : string; file f : text; once : boolean := false) is
      variable l : line;
      constant prefix : string := "note: " & what;
    begin
      assert not once report prefix severity note;
      write(l, what);
      writeline(f, l);
    end procedure;
    procedure tally is
    begin
      scan : for i in v'range loop
        case v(i) is
          when '1' => seen := seen + 1;
          when others => next scan;
        end case;
        exit scan when seen = limit;
      end loop;
      null;
    end procedure;
  begin
    tally;
    note("tally", log);
    note(integer'image(seen), log, true);
    total <= clamp(seen);
  end process;
end architecture;
