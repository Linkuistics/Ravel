# Load the tap entry with the same Homebrew DSL as the product formula.
require "formula"
file = Pathname(ARGV.fetch(0))
formula = Formulary.from_contents("grove", file, file.read)
raise "wrong final Grove version" unless formula.version.to_s == "22.15.0"
raise "Grove is still installable" unless formula.disabled?
raise "missing migration instructions" unless formula.disable_reason.include?("https://github.com/Linkuistics/Ravel/releases/tag/v2.1.0")
raise "wrong replacement" unless formula.disable_replacement_formula == "linkuistics/taps/ravel"
puts "release-formula: Homebrew reports Grove disabled in favour of Ravel"
