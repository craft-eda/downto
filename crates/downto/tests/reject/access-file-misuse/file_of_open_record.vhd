package capture_pkg is
  type frame is record
    stamp : natural;
    payload : bit_vector;
  end record;
  type frame_file is file of frame;
  procedure store(file log : frame_file; f : in frame);
  procedure stamp_of(f : in frame; t : out natural);
end package capture_pkg;

package body capture_pkg is
  procedure store(file log : frame_file; f : in frame) is
  begin
    write(log, f);
  end procedure;
  procedure stamp_of(f : in frame; t : out natural) is
  begin
    t := f.stamp;
  end procedure;
end package body capture_pkg;
