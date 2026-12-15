package id.ardan.konvertersatuan;
import android.app.*;
import android.graphics.Color;
import android.os.Bundle;
import android.text.InputType;
import android.view.Gravity;
import android.widget.*;
import java.util.*;

public class MainActivity extends Activity {
    Ui ui;String category="Panjang";Spinner from,to;EditText value;TextView result,note;
    final Map<String,String[]> units=new LinkedHashMap<>();final Map<String,double[]> factors=new HashMap<>();
    protected void onCreate(Bundle b){super.onCreate(b);ui=new Ui(this,Color.rgb(29,78,216));
      getWindow().setStatusBarColor(ui.bg);getWindow().setNavigationBarColor(ui.bg);setup();render();}
    void setup(){units.put("Panjang",new String[]{"Milimeter","Sentimeter","Meter","Kilometer","Inci","Kaki","Mil"});
      factors.put("Panjang",new double[]{0.001,0.01,1,1000,0.0254,0.3048,1609.344});
      units.put("Berat",new String[]{"Gram","Kilogram","Ons","Pon","Ton"});
      factors.put("Berat",new double[]{0.001,1,0.1,0.453592,1000});
      units.put("Suhu",new String[]{"Celsius","Fahrenheit","Kelvin"});
      units.put("Volume",new String[]{"Mililiter","Liter","Gelas","Galon"});
      factors.put("Volume",new double[]{0.001,1,0.24,3.78541});
      units.put("Waktu",new String[]{"Detik","Menit","Jam","Hari","Minggu"});
      factors.put("Waktu",new double[]{1,60,3600,86400,604800});}
    void render(){LinearLayout c=ui.column();ui.header(c,"⇄","Konverter Satuan","Cepat, tanpa iklan");
      LinearLayout chips=ui.row();for(String cat:units.keySet()){Button b=cat.equals(category)?ui.primary(cat):ui.secondary(cat);
        b.setTextSize(12);b.setPadding(ui.dp(6),0,ui.dp(6),0);b.setOnClickListener(v->{category=cat;render();});
        LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(0,ui.dp(42),1);p.setMargins(0,0,ui.dp(6),0);chips.addView(b,p);}
      ui.add(c,chips);ui.space(c,18);LinearLayout card=ui.card();card.addView(ui.label("Nilai"));
      value=ui.input("Contoh 1,5",InputType.TYPE_CLASS_NUMBER|InputType.TYPE_NUMBER_FLAG_DECIMAL|InputType.TYPE_NUMBER_FLAG_SIGNED);
      value.setTextSize(24);ui.add(card,value,8);
      from=spinner();to=spinner();LinearLayout selectors=ui.row();
      selectors.addView(from,new LinearLayout.LayoutParams(0,ui.dp(52),1));
      Button swap=ui.secondary("⇄");swap.setOnClickListener(v->{int a=from.getSelectedItemPosition();
        from.setSelection(to.getSelectedItemPosition());to.setSelection(a);convert();});
      LinearLayout.LayoutParams sp=new LinearLayout.LayoutParams(ui.dp(52),ui.dp(52));sp.setMargins(ui.dp(8),0,ui.dp(8),0);
      selectors.addView(swap,sp);selectors.addView(to,new LinearLayout.LayoutParams(0,ui.dp(52),1));
      ui.add(card,selectors,12);ui.add(c,card);
      Button go=ui.primary("Konversi");go.setOnClickListener(v->convert());ui.add(c,go,16);
      LinearLayout out=ui.card();out.setGravity(Gravity.CENTER_HORIZONTAL);out.addView(ui.label("Hasil"));
      result=ui.text("—",30,ui.ink,true);result.setGravity(Gravity.CENTER);result.setPadding(0,ui.dp(8),0,0);out.addView(result);
      note=ui.text("Isi nilai lalu tekan Konversi.",13,ui.muted,false);note.setGravity(Gravity.CENTER);out.addView(note);
      ui.add(c,out,18);setContentView(ui.screen(c,null));}
    Spinner spinner(){Spinner s=new Spinner(this);s.setAdapter(new ArrayAdapter<>(this,
      android.R.layout.simple_spinner_dropdown_item,units.get(category)));
      s.setBackground(ui.shape(ui.surface2,12));s.setPadding(ui.dp(12),0,ui.dp(12),0);return s;}
    void convert(){try{double v=Double.parseDouble(value.getText().toString().trim().replace(',','.'));
        int a=from.getSelectedItemPosition(),b=to.getSelectedItemPosition();double out;
        if(category.equals("Suhu")){double celsius=a==0?v:a==1?(v-32)*5/9:v-273.15;
          out=b==0?celsius:b==1?celsius*9/5+32:celsius+273.15;}
        else out=v*factors.get(category)[a]/factors.get(category)[b];
        result.setText(trim(out)+" "+units.get(category)[b]);
        note.setText(trim(v)+" "+units.get(category)[a]+" = "+trim(out)+" "+units.get(category)[b]);}
      catch(Exception e){ui.toast("Isi nilai angka yang benar");}}
    String trim(double v){String s=String.format(Locale.US,"%.6f",v);s=s.replaceAll("0+$","").replaceAll("\\.$","");
      return s.replace('.',',');}
}
