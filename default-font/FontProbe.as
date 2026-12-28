package {
    import flash.display.Sprite;
    import flash.text.TextField;
    import flash.text.TextFormat;

    public class FontProbe extends Sprite {
        public function FontProbe() {
            graphics.beginFill(0xFFFFFF);
            graphics.drawRect(0, 0, 640, 388);
            graphics.endFill();
            label(20, 10, "Requested family", "_sans", 20);
            label(287, 10, "Device text", "_sans", 20);
            label(524, 10, "Width", "_sans", 20);
            var fonts:Array = ["Arial", "_sans", "Liberation Sans", "DejaVu Sans", "DejaVu Sans,Arial"];
            for (var i:int = 0; i < fonts.length; i++) {
                var y:int=50+i*66;
                graphics.beginFill(i%2 ? 0xF5F7F9 : 0xE6F2F1);
                graphics.drawRect(0, y, 640, 64);
                graphics.endFill();
                label(20, y+12, fonts[i], "_sans", 19);
                var v:TextField = label(287, y, "مكتبة", fonts[i], 36);
                label(524, y+12, v.textWidth+" px", "_sans", 19);
            }
        }
        private function label(xx:int, yy:int, s:String, family:String, pt:int):TextField {
            var f:TextField = new TextField();
            f.x=xx;
            f.y=yy;
            f.width=262;
            f.height=62;
            f.defaultTextFormat = new TextFormat(family, pt, 0x153D52);
            f.text=s;
            addChild(f);
            return f;
        }
    }
}
