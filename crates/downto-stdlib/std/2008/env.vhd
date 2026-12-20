-- Package ENV for the VHDL-2008 profile of downto.
--
-- Written for the downto project from the facts of IEEE Std 1076-2008,
-- clause 16.5. See PROVENANCE.md in the crate root.
--
-- Every subprogram declared here is decorated with the FOREIGN attribute
-- and implemented by an intrinsic. The package body holds placeholder
-- bodies so that the design file is complete.

package ENV is

  procedure STOP (STATUS : INTEGER);
  procedure STOP;

  procedure FINISH (STATUS : INTEGER);
  procedure FINISH;

  function RESOLUTION_LIMIT return DELAY_LENGTH;

  -- Intrinsic bindings (see PROVENANCE.md).

  attribute FOREIGN of STOP [INTEGER] : procedure is "downto:intrinsic std.env.stop [integer]";
  attribute FOREIGN of STOP [] : procedure is "downto:intrinsic std.env.stop []";
  attribute FOREIGN of FINISH [INTEGER] : procedure is
    "downto:intrinsic std.env.finish [integer]";
  attribute FOREIGN of FINISH [] : procedure is "downto:intrinsic std.env.finish []";
  attribute FOREIGN of RESOLUTION_LIMIT [return DELAY_LENGTH] : function is
    "downto:intrinsic std.env.resolution_limit [return delay_length]";

end package ENV;

-- Placeholder bodies. Each subprogram above is decorated with FOREIGN and is
-- executed by an intrinsic; reaching one of these bodies is a failure.

package body ENV is

  procedure STOP (STATUS : INTEGER) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure STOP;

  procedure STOP is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure STOP;

  procedure FINISH (STATUS : INTEGER) is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure FINISH;

  procedure FINISH is
  begin
    report "intrinsic not bound" severity FAILURE;
  end procedure FINISH;

  function RESOLUTION_LIMIT return DELAY_LENGTH is
  begin
    report "intrinsic not bound" severity FAILURE;
  end function RESOLUTION_LIMIT;

end package body ENV;
