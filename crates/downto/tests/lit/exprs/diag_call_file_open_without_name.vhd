-- Only the Open_Kind parameter of FILE_OPEN has a default (LRM 5.5.2): a
-- call without the External_Name or the file, also through an alias, and a
-- FILE_CLOSE or FLUSH with a second actual, or a FILE_OPEN with one too
-- many, match no operation (DT0315).
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.fo package t.vhd
-- CHECK-NEXT: work.fo package body t.vhd
-- CHECK-NEXT:   267..279 file_open(f) : error
-- CHECK-NEXT:   277..278 f : work.fo.ft
-- CHECK-NEXT:   285..301 file_open(st, t) : error
-- CHECK-NEXT:   295..297 st : std.standard.file_open_status
-- CHECK-NEXT:   299..300 t : std.textio.text
-- CHECK-NEXT:   307..343 file_open(f, open_kind => read_mode) : error
-- CHECK-NEXT:   317..318 f : work.fo.ft
-- CHECK-NEXT:   333..342 read_mode : std.standard.file_open_kind via std.standard.read_mode
-- CHECK-NEXT:   349..355 fo1(f) : error
-- CHECK-NEXT:   353..354 f : work.fo.ft
-- CHECK-NEXT:   361..385 file_close(f, read_mode) : error
-- CHECK-NEXT:   372..373 f : work.fo.ft
-- CHECK-NEXT:   375..384 read_mode : std.standard.file_open_kind via std.standard.read_mode
-- CHECK-NEXT:   391..411 flush(t, write_mode) : error
-- CHECK-NEXT:   397..398 t : std.textio.text
-- CHECK-NEXT:   400..410 write_mode : std.standard.file_open_kind via std.standard.write_mode
-- CHECK-NEXT:   417..460 file_open(st, f, "x", read_mode, read_mode) : error
-- CHECK-NEXT:   427..429 st : std.standard.file_open_status
-- CHECK-NEXT:   431..432 f : work.fo.ft
-- CHECK-NEXT:   434..437 "x" : deferred (context)
-- CHECK-NEXT:   439..448 read_mode : std.standard.file_open_kind via std.standard.read_mode
-- CHECK-NEXT:   450..459 read_mode : std.standard.file_open_kind via std.standard.read_mode
-- CHECK-NEXT: t.vhd:267..279: error[DT0315]: no visible procedure file_open accepts ft
-- CHECK-NEXT: t.vhd:285..301: error[DT0315]: no visible procedure file_open accepts file_open_status, text
-- CHECK-NEXT: t.vhd:307..343: error[DT0315]: no visible procedure file_open accepts ft, file_open_kind
-- CHECK-NEXT: t.vhd:349..355: error[DT0315]: no visible procedure fo1 accepts ft
-- CHECK-NEXT: t.vhd:361..385: error[DT0315]: no visible procedure file_close accepts ft, file_open_kind
-- CHECK-NEXT: t.vhd:391..411: error[DT0315]: no visible procedure flush accepts text, file_open_kind
-- CHECK-NEXT: t.vhd:417..460: error[DT0315]: no visible procedure file_open accepts file_open_status, ft, a string literal, file_open_kind, file_open_kind
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
use std.textio.all;
package fo is
  type ft is file of integer;
  procedure p;
end package;
package body fo is
  alias fo1 is file_open [ft, string, file_open_kind];
  procedure p is
    file f : ft;
    file t : text;
    variable st : file_open_status;
  begin
    file_open(f);
    file_open(st, t);
    file_open(f, open_kind => read_mode);
    fo1(f);
    file_close(f, read_mode);
    flush(t, write_mode);
    file_open(st, f, "x", read_mode, read_mode);
  end procedure;
end package body;
