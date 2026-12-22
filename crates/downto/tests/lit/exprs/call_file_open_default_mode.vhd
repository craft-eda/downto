-- The Open_Kind parameter of both forms of the implicitly declared FILE_OPEN
-- defaults to READ_MODE (LRM 5.5.2), so a call may leave it out, by position
-- or by name, may give it as `open`, and may call FILE_OPEN through an alias
-- of either form; files of TEXT and of other types alike.
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.fo2 package t.vhd
-- CHECK-NEXT: work.fo2 package body t.vhd
-- CHECK-NEXT:   210..227 file_open(f, "x") : procedure via implicit file_open [work.fo2.ft, std.standard.string, std.standard.file_open_kind] of work.fo2.ft
-- CHECK-NEXT:   220..221 f : work.fo2.ft
-- CHECK-NEXT:   223..226 "x" : std.standard.string
-- CHECK-NEXT:   233..250 file_open(t, "x") : procedure via implicit file_open [std.textio.text, std.standard.string, std.standard.file_open_kind] of std.textio.text
-- CHECK-NEXT:   243..244 t : std.textio.text
-- CHECK-NEXT:   246..249 "x" : std.standard.string
-- CHECK-NEXT:   256..277 file_open(st, f, "x") : procedure via implicit file_open [std.standard.file_open_status, work.fo2.ft, std.standard.string, std.standard.file_open_kind] of work.fo2.ft
-- CHECK-NEXT:   266..268 st : std.standard.file_open_status
-- CHECK-NEXT:   270..271 f : work.fo2.ft
-- CHECK-NEXT:   273..276 "x" : std.standard.string
-- CHECK-NEXT:   283..304 file_open(st, t, "x") : procedure via implicit file_open [std.standard.file_open_status, std.textio.text, std.standard.string, std.standard.file_open_kind] of std.textio.text
-- CHECK-NEXT:   293..295 st : std.standard.file_open_status
-- CHECK-NEXT:   297..298 t : std.textio.text
-- CHECK-NEXT:   300..303 "x" : std.standard.string
-- CHECK-NEXT:   310..339 file_open(f, "x", write_mode) : procedure via implicit file_open [work.fo2.ft, std.standard.string, std.standard.file_open_kind] of work.fo2.ft
-- CHECK-NEXT:   320..321 f : work.fo2.ft
-- CHECK-NEXT:   323..326 "x" : std.standard.string
-- CHECK-NEXT:   328..338 write_mode : std.standard.file_open_kind via std.standard.write_mode
-- CHECK-NEXT:   345..377 file_open(st, f, "x", read_mode) : procedure via implicit file_open [std.standard.file_open_status, work.fo2.ft, std.standard.string, std.standard.file_open_kind] of work.fo2.ft
-- CHECK-NEXT:   355..357 st : std.standard.file_open_status
-- CHECK-NEXT:   359..360 f : work.fo2.ft
-- CHECK-NEXT:   362..365 "x" : std.standard.string
-- CHECK-NEXT:   367..376 read_mode : std.standard.file_open_kind via std.standard.read_mode
-- CHECK-NEXT:   383..422 file_open(f => f, external_name => "x") : procedure via implicit file_open [work.fo2.ft, std.standard.string, std.standard.file_open_kind] of work.fo2.ft
-- CHECK-NEXT:   398..399 f : work.fo2.ft
-- CHECK-NEXT:   418..421 "x" : std.standard.string
-- CHECK-NEXT:   428..481 file_open(status => st, f => t, external_name => "x") : procedure via implicit file_open [std.standard.file_open_status, std.textio.text, std.standard.string, std.standard.file_open_kind] of std.textio.text
-- CHECK-NEXT:   448..450 st : std.standard.file_open_status
-- CHECK-NEXT:   457..458 t : std.textio.text
-- CHECK-NEXT:   477..480 "x" : std.standard.string
-- CHECK-NEXT: work.fo3 package t.vhd
-- CHECK-NEXT: work.fo3 package body t.vhd
-- CHECK-NEXT:   800..810 fo(f, "y") : procedure via implicit file_open [work.fo2.ft, std.standard.string, std.standard.file_open_kind] of work.fo2.ft
-- CHECK-NEXT:   803..804 f : work.fo2.ft
-- CHECK-NEXT:   806..809 "y" : std.standard.string
-- CHECK-NEXT:   816..831 fos(st, f, "y") : procedure via implicit file_open [std.standard.file_open_status, work.fo2.ft, std.standard.string, std.standard.file_open_kind] of work.fo2.ft
-- CHECK-NEXT:   820..822 st : std.standard.file_open_status
-- CHECK-NEXT:   824..825 f : work.fo2.ft
-- CHECK-NEXT:   827..830 "y" : std.standard.string
-- CHECK-NEXT:   837..873 file_open(f, "x", open_kind => open) : procedure via implicit file_open [work.fo2.ft, std.standard.string, std.standard.file_open_kind] of work.fo2.ft
-- CHECK-NEXT:   847..848 f : work.fo2.ft
-- CHECK-NEXT:   850..853 "x" : std.standard.string
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
use std.textio.all;
package fo2 is type ft is file of integer; procedure p; end package;
package body fo2 is
  procedure p is
    file f : ft;
    file t : text;
    variable st : file_open_status;
  begin
    file_open(f, "x");
    file_open(t, "x");
    file_open(st, f, "x");
    file_open(st, t, "x");
    file_open(f, "x", write_mode);
    file_open(st, f, "x", read_mode);
    file_open(f => f, external_name => "x");
    file_open(status => st, f => t, external_name => "x");
  end procedure;
end package body;
use work.fo2.all;
package fo3 is
  alias fo is file_open [ft, string, file_open_kind];
  alias fos is file_open [file_open_status, ft, string, file_open_kind];
  procedure q;
end;
package body fo3 is
  procedure q is
    file f : ft;
    variable st : file_open_status;
  begin
    fo(f, "y");
    fos(st, f, "y");
    file_open(f, "x", open_kind => open);
  end;
end;
