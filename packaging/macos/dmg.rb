# frozen_string_literal: true

# native-packages supplies an owned copy, already signed when Apple credentials
# are configured. Keep it unchanged and package only this input.
require "fileutils"
require "tmpdir"

payload, output = ARGV
abort "usage: dmg.rb PAYLOAD OUTPUT.dmg" unless payload && output
abort "output already exists: #{output}" if File.exist?(output)
Dir.mktmpdir("whatsappRust-dmg-") do |directory|
  FileUtils.cp_r(File.join(payload, "."), directory, preserve: true)
  File.symlink("/Applications", File.join(directory, "Applications"))
  # hdiutil sizes an image from -srcfolder by estimate, and on GitHub's macOS
  # runners that estimate has come up short ("No space left on device"), so
  # give it the payload's size with room to spare, and try again if it fails.
  kilobytes = Integer(`du -sk "#{directory}"`.split.first)
  megabytes = kilobytes * 13 / 10 / 1024 + 64
  created = 3.times.any? do |attempt|
    FileUtils.rm_f(output)
    sleep(5 * attempt)
    system("hdiutil", "create", "-volname", "whatsappRust", "-srcfolder", directory,
      "-size", "#{megabytes}m", "-format", "UDZO", output)
  end
  unless created
    system("df", "-h", Dir.tmpdir, File.dirname(File.expand_path(output)))
    abort "DMG creation failed"
  end
  # hdiutil verify can race the diskimages helper right after
  # creation ("Resource temporarily unavailable", dry run
  # 50452664000); the same DMG verified on a rerun. Retry briefly
  # instead of failing the whole packaging job on that race.
  verified = 3.times.any? do |attempt|
    if system("hdiutil", "verify", output)
      true
    else
      sleep(5 * (attempt + 1)) if attempt < 2
      false
    end
  end
  abort "DMG verification failed" unless verified
end
