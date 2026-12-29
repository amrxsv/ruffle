package {
    import flash.display.Sprite;
    import flash.text.engine.*;

    public class Test extends Sprite {
        public function Test() {
            var source:String = "Ali \u2066SKU-42\u2069 مرحبا (123) \uD83D\uDE00";
            var block:TextBlock = new TextBlock(new TextElement(source, new ElementFormat()),
                null, null, "rotate0", "roman", 1);
            trace(block.bidiLevel);
            var line:TextLine = block.createTextLine(null, 500);
            trace(line.rawTextLength == source.length);
            trace(line.specifiedWidth);
            trace(block.content.rawText == source);
            block.bidiLevel = 1;
            trace(line.validity);
            block.bidiLevel = 0;
            trace(line.validity);
            trace(block.firstInvalidLine === line);
            var fresh:TextLine = block.recreateTextLine(line, null, 500);
            trace(fresh.validity);
            trace(block.firstInvalidLine);
            trace(fresh.rawTextLength == source.length);
            trace(block.content.rawText == source);
        }
    }
}
