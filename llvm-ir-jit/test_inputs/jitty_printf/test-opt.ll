; ModuleID = 'jitty_printf/test.c'
source_filename = "jitty_printf/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.__va_list_tag = type { i32, i32, ptr, ptr }

@.str = private unnamed_addr constant [56 x i8] c"%s: %02d %02d %02d %02d %02d %02d %02d %02d %02d %02d!\0A\00", align 1
@.str.1 = private unnamed_addr constant [12 x i8] c"Hello World\00", align 1
@do_print.DIGIT = internal unnamed_addr constant [17 x i8] c"0123456789abcdef\00", align 16
@do_print.DIGIT_UPPER = internal unnamed_addr constant [17 x i8] c"0123456789ABCDEF\00", align 16

; Function Attrs: noinline nounwind uwtable
define dso_local void @kputchar(ptr nocapture noundef readonly %0, ptr noundef %1, i8 noundef signext %2) local_unnamed_addr #0 {
  tail call void %0(ptr noundef %1, i8 noundef signext %2) #8
  ret void
}

; Function Attrs: noinline nounwind uwtable
define dso_local void @kprintf(ptr nocapture noundef readonly %0, ...) local_unnamed_addr #0 {
  %2 = alloca [1 x %struct.__va_list_tag], align 16
  call void @llvm.lifetime.start.p0(i64 24, ptr nonnull %2) #8
  call void @llvm.va_start(ptr nonnull %2)
  call fastcc void @do_vprintf(ptr noundef %0, ptr noundef nonnull %2)
  call void @llvm.va_end(ptr nonnull %2)
  call void @llvm.lifetime.end.p0(i64 24, ptr nonnull %2) #8
  ret void
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) #1

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn
declare void @llvm.va_start(ptr) #2

; Function Attrs: noinline nounwind uwtable
define internal fastcc void @do_vprintf(ptr nocapture noundef readonly %0, ptr nocapture noundef %1) unnamed_addr #0 {
  %3 = getelementptr inbounds %struct.__va_list_tag, ptr %1, i64 0, i32 2
  %4 = getelementptr inbounds %struct.__va_list_tag, ptr %1, i64 0, i32 3
  br label %5

5:                                                ; preds = %372, %2
  %6 = phi ptr [ %0, %2 ], [ %374, %372 ]
  %7 = load i8, ptr %6, align 1, !tbaa !5
  switch i8 %7, label %8 [
    i8 0, label %375
    i8 37, label %9
  ]

8:                                                ; preds = %5
  tail call void @kputchar(ptr noundef nonnull @write, ptr noundef null, i8 noundef signext %7)
  br label %372

9:                                                ; preds = %5
  %10 = getelementptr inbounds i8, ptr %6, i64 1
  %11 = load i8, ptr %10, align 1, !tbaa !5
  switch i8 %11, label %15 [
    i8 45, label %12
    i8 43, label %12
    i8 32, label %12
    i8 48, label %12
  ]

12:                                               ; preds = %9, %9, %9, %9
  %13 = getelementptr inbounds i8, ptr %6, i64 2
  %14 = load i8, ptr %13, align 1, !tbaa !5
  br label %15

15:                                               ; preds = %9, %12
  %16 = phi i8 [ %14, %12 ], [ %11, %9 ]
  %17 = phi ptr [ %13, %12 ], [ %10, %9 ]
  %18 = phi i8 [ %11, %12 ], [ 0, %9 ]
  %19 = add i8 %16, -48
  %20 = icmp ult i8 %19, 10
  br i1 %20, label %21, label %33

21:                                               ; preds = %15, %21
  %22 = phi i8 [ %30, %21 ], [ %16, %15 ]
  %23 = phi i32 [ %28, %21 ], [ 0, %15 ]
  %24 = phi ptr [ %29, %21 ], [ %17, %15 ]
  %25 = mul nsw i32 %23, 10
  %26 = add nsw i8 %22, -48
  %27 = zext nneg i8 %26 to i32
  %28 = add nsw i32 %25, %27
  %29 = getelementptr inbounds i8, ptr %24, i64 1
  %30 = load i8, ptr %29, align 1, !tbaa !5
  %31 = add i8 %30, -48
  %32 = icmp ult i8 %31, 10
  br i1 %32, label %21, label %33, !llvm.loop !8

33:                                               ; preds = %21, %15
  %34 = phi i8 [ %16, %15 ], [ %30, %21 ]
  %35 = phi ptr [ %17, %15 ], [ %29, %21 ]
  %36 = phi i32 [ 0, %15 ], [ %28, %21 ]
  %37 = icmp eq i8 %34, 46
  br i1 %37, label %38, label %55

38:                                               ; preds = %33
  %39 = getelementptr inbounds i8, ptr %35, i64 1
  %40 = load i8, ptr %39, align 1, !tbaa !5
  %41 = add i8 %40, -48
  %42 = icmp ult i8 %41, 10
  br i1 %42, label %43, label %57

43:                                               ; preds = %38, %43
  %44 = phi i8 [ %52, %43 ], [ %40, %38 ]
  %45 = phi ptr [ %51, %43 ], [ %39, %38 ]
  %46 = phi i32 [ %50, %43 ], [ 0, %38 ]
  %47 = mul nsw i32 %46, 10
  %48 = add nsw i8 %44, -48
  %49 = zext nneg i8 %48 to i32
  %50 = add nsw i32 %47, %49
  %51 = getelementptr inbounds i8, ptr %45, i64 1
  %52 = load i8, ptr %51, align 1, !tbaa !5
  %53 = add i8 %52, -48
  %54 = icmp ult i8 %53, 10
  br i1 %54, label %43, label %57, !llvm.loop !10

55:                                               ; preds = %33
  %56 = load i8, ptr %35, align 1, !tbaa !5
  br label %57

57:                                               ; preds = %43, %38, %55
  %58 = phi i8 [ %56, %55 ], [ %40, %38 ], [ %52, %43 ]
  %59 = phi ptr [ %35, %55 ], [ %39, %38 ], [ %51, %43 ]
  %60 = phi i32 [ 1, %55 ], [ 0, %38 ], [ %50, %43 ]
  switch i8 %58, label %69 [
    i8 104, label %61
    i8 108, label %63
    i8 122, label %63
  ]

61:                                               ; preds = %57
  %62 = getelementptr inbounds i8, ptr %59, i64 1
  br label %69

63:                                               ; preds = %57, %57
  %64 = getelementptr inbounds i8, ptr %59, i64 1
  %65 = load i8, ptr %64, align 1, !tbaa !5
  %66 = icmp eq i8 %65, 108
  br i1 %66, label %67, label %74

67:                                               ; preds = %63
  %68 = getelementptr inbounds i8, ptr %59, i64 2
  br label %69

69:                                               ; preds = %61, %67, %57
  %70 = phi ptr [ %59, %57 ], [ %62, %61 ], [ %68, %67 ]
  %71 = phi i1 [ false, %57 ], [ false, %61 ], [ true, %67 ]
  %72 = phi i1 [ false, %57 ], [ true, %61 ], [ false, %67 ]
  %73 = load i8, ptr %70, align 1, !tbaa !5
  br label %74

74:                                               ; preds = %69, %63
  %75 = phi i8 [ %73, %69 ], [ %65, %63 ]
  %76 = phi ptr [ %70, %69 ], [ %64, %63 ]
  %77 = phi i1 [ %71, %69 ], [ false, %63 ]
  %78 = phi i1 [ false, %69 ], [ true, %63 ]
  %79 = phi i1 [ %72, %69 ], [ false, %63 ]
  switch i8 %75, label %370 [
    i8 37, label %80
    i8 99, label %81
    i8 117, label %96
    i8 111, label %156
    i8 120, label %216
    i8 88, label %216
    i8 100, label %279
    i8 105, label %279
    i8 112, label %340
    i8 115, label %356
  ]

80:                                               ; preds = %74
  tail call void @kputchar(ptr noundef nonnull @write, ptr noundef null, i8 noundef signext 37)
  br label %372

81:                                               ; preds = %74
  %82 = load i32, ptr %1, align 8
  %83 = icmp ult i32 %82, 41
  br i1 %83, label %84, label %89

84:                                               ; preds = %81
  %85 = load ptr, ptr %4, align 8
  %86 = zext nneg i32 %82 to i64
  %87 = getelementptr i8, ptr %85, i64 %86
  %88 = add nuw nsw i32 %82, 8
  store i32 %88, ptr %1, align 8
  br label %92

89:                                               ; preds = %81
  %90 = load ptr, ptr %3, align 8
  %91 = getelementptr i8, ptr %90, i64 8
  store ptr %91, ptr %3, align 8
  br label %92

92:                                               ; preds = %89, %84
  %93 = phi ptr [ %87, %84 ], [ %90, %89 ]
  %94 = load i32, ptr %93, align 4
  %95 = trunc i32 %94 to i8
  tail call void @kputchar(ptr noundef nonnull @write, ptr noundef null, i8 noundef signext %95)
  br label %372

96:                                               ; preds = %74
  %97 = load i32, ptr %1, align 8
  %98 = icmp ult i32 %97, 41
  br i1 %77, label %99, label %111

99:                                               ; preds = %96
  br i1 %98, label %100, label %105

100:                                              ; preds = %99
  %101 = load ptr, ptr %4, align 8
  %102 = zext nneg i32 %97 to i64
  %103 = getelementptr i8, ptr %101, i64 %102
  %104 = add nuw nsw i32 %97, 8
  store i32 %104, ptr %1, align 8
  br label %108

105:                                              ; preds = %99
  %106 = load ptr, ptr %3, align 8
  %107 = getelementptr i8, ptr %106, i64 8
  store ptr %107, ptr %3, align 8
  br label %108

108:                                              ; preds = %105, %100
  %109 = phi ptr [ %103, %100 ], [ %106, %105 ]
  %110 = load i64, ptr %109, align 8
  br label %152

111:                                              ; preds = %96
  br i1 %78, label %112, label %124

112:                                              ; preds = %111
  br i1 %98, label %113, label %118

113:                                              ; preds = %112
  %114 = load ptr, ptr %4, align 8
  %115 = zext nneg i32 %97 to i64
  %116 = getelementptr i8, ptr %114, i64 %115
  %117 = add nuw nsw i32 %97, 8
  store i32 %117, ptr %1, align 8
  br label %121

118:                                              ; preds = %112
  %119 = load ptr, ptr %3, align 8
  %120 = getelementptr i8, ptr %119, i64 8
  store ptr %120, ptr %3, align 8
  br label %121

121:                                              ; preds = %118, %113
  %122 = phi ptr [ %116, %113 ], [ %119, %118 ]
  %123 = load i64, ptr %122, align 8
  br label %152

124:                                              ; preds = %111
  br i1 %79, label %125, label %139

125:                                              ; preds = %124
  br i1 %98, label %126, label %131

126:                                              ; preds = %125
  %127 = load ptr, ptr %4, align 8
  %128 = zext nneg i32 %97 to i64
  %129 = getelementptr i8, ptr %127, i64 %128
  %130 = add nuw nsw i32 %97, 8
  store i32 %130, ptr %1, align 8
  br label %134

131:                                              ; preds = %125
  %132 = load ptr, ptr %3, align 8
  %133 = getelementptr i8, ptr %132, i64 8
  store ptr %133, ptr %3, align 8
  br label %134

134:                                              ; preds = %131, %126
  %135 = phi ptr [ %129, %126 ], [ %132, %131 ]
  %136 = load i32, ptr %135, align 4
  %137 = and i32 %136, 65535
  %138 = zext nneg i32 %137 to i64
  br label %152

139:                                              ; preds = %124
  br i1 %98, label %140, label %145

140:                                              ; preds = %139
  %141 = load ptr, ptr %4, align 8
  %142 = zext nneg i32 %97 to i64
  %143 = getelementptr i8, ptr %141, i64 %142
  %144 = add nuw nsw i32 %97, 8
  store i32 %144, ptr %1, align 8
  br label %148

145:                                              ; preds = %139
  %146 = load ptr, ptr %3, align 8
  %147 = getelementptr i8, ptr %146, i64 8
  store ptr %147, ptr %3, align 8
  br label %148

148:                                              ; preds = %145, %140
  %149 = phi ptr [ %143, %140 ], [ %146, %145 ]
  %150 = load i32, ptr %149, align 4
  %151 = zext i32 %150 to i64
  br label %152

152:                                              ; preds = %121, %148, %134, %108
  %153 = phi i64 [ %110, %108 ], [ %123, %121 ], [ %138, %134 ], [ %151, %148 ]
  %154 = sext i32 %36 to i64
  %155 = sext i32 %60 to i64
  tail call fastcc void @kprint(i8 noundef signext %18, i64 noundef %154, i64 noundef %155, i32 noundef 0, i64 noundef %153, i32 noundef 10, i32 noundef 0)
  br label %372

156:                                              ; preds = %74
  %157 = load i32, ptr %1, align 8
  %158 = icmp ult i32 %157, 41
  br i1 %77, label %159, label %171

159:                                              ; preds = %156
  br i1 %158, label %160, label %165

160:                                              ; preds = %159
  %161 = load ptr, ptr %4, align 8
  %162 = zext nneg i32 %157 to i64
  %163 = getelementptr i8, ptr %161, i64 %162
  %164 = add nuw nsw i32 %157, 8
  store i32 %164, ptr %1, align 8
  br label %168

165:                                              ; preds = %159
  %166 = load ptr, ptr %3, align 8
  %167 = getelementptr i8, ptr %166, i64 8
  store ptr %167, ptr %3, align 8
  br label %168

168:                                              ; preds = %165, %160
  %169 = phi ptr [ %163, %160 ], [ %166, %165 ]
  %170 = load i64, ptr %169, align 8
  br label %212

171:                                              ; preds = %156
  br i1 %78, label %172, label %184

172:                                              ; preds = %171
  br i1 %158, label %173, label %178

173:                                              ; preds = %172
  %174 = load ptr, ptr %4, align 8
  %175 = zext nneg i32 %157 to i64
  %176 = getelementptr i8, ptr %174, i64 %175
  %177 = add nuw nsw i32 %157, 8
  store i32 %177, ptr %1, align 8
  br label %181

178:                                              ; preds = %172
  %179 = load ptr, ptr %3, align 8
  %180 = getelementptr i8, ptr %179, i64 8
  store ptr %180, ptr %3, align 8
  br label %181

181:                                              ; preds = %178, %173
  %182 = phi ptr [ %176, %173 ], [ %179, %178 ]
  %183 = load i64, ptr %182, align 8
  br label %212

184:                                              ; preds = %171
  br i1 %79, label %185, label %199

185:                                              ; preds = %184
  br i1 %158, label %186, label %191

186:                                              ; preds = %185
  %187 = load ptr, ptr %4, align 8
  %188 = zext nneg i32 %157 to i64
  %189 = getelementptr i8, ptr %187, i64 %188
  %190 = add nuw nsw i32 %157, 8
  store i32 %190, ptr %1, align 8
  br label %194

191:                                              ; preds = %185
  %192 = load ptr, ptr %3, align 8
  %193 = getelementptr i8, ptr %192, i64 8
  store ptr %193, ptr %3, align 8
  br label %194

194:                                              ; preds = %191, %186
  %195 = phi ptr [ %189, %186 ], [ %192, %191 ]
  %196 = load i32, ptr %195, align 4
  %197 = and i32 %196, 65535
  %198 = zext nneg i32 %197 to i64
  br label %212

199:                                              ; preds = %184
  br i1 %158, label %200, label %205

200:                                              ; preds = %199
  %201 = load ptr, ptr %4, align 8
  %202 = zext nneg i32 %157 to i64
  %203 = getelementptr i8, ptr %201, i64 %202
  %204 = add nuw nsw i32 %157, 8
  store i32 %204, ptr %1, align 8
  br label %208

205:                                              ; preds = %199
  %206 = load ptr, ptr %3, align 8
  %207 = getelementptr i8, ptr %206, i64 8
  store ptr %207, ptr %3, align 8
  br label %208

208:                                              ; preds = %205, %200
  %209 = phi ptr [ %203, %200 ], [ %206, %205 ]
  %210 = load i32, ptr %209, align 4
  %211 = zext i32 %210 to i64
  br label %212

212:                                              ; preds = %181, %208, %194, %168
  %213 = phi i64 [ %170, %168 ], [ %183, %181 ], [ %198, %194 ], [ %211, %208 ]
  %214 = sext i32 %36 to i64
  %215 = sext i32 %60 to i64
  tail call fastcc void @kprint(i8 noundef signext %18, i64 noundef %214, i64 noundef %215, i32 noundef 0, i64 noundef %213, i32 noundef 8, i32 noundef 0)
  br label %372

216:                                              ; preds = %74, %74
  %217 = load i32, ptr %1, align 8
  %218 = icmp ult i32 %217, 41
  br i1 %77, label %219, label %231

219:                                              ; preds = %216
  br i1 %218, label %220, label %225

220:                                              ; preds = %219
  %221 = load ptr, ptr %4, align 8
  %222 = zext nneg i32 %217 to i64
  %223 = getelementptr i8, ptr %221, i64 %222
  %224 = add nuw nsw i32 %217, 8
  store i32 %224, ptr %1, align 8
  br label %228

225:                                              ; preds = %219
  %226 = load ptr, ptr %3, align 8
  %227 = getelementptr i8, ptr %226, i64 8
  store ptr %227, ptr %3, align 8
  br label %228

228:                                              ; preds = %225, %220
  %229 = phi ptr [ %223, %220 ], [ %226, %225 ]
  %230 = load i64, ptr %229, align 8
  br label %272

231:                                              ; preds = %216
  br i1 %78, label %232, label %244

232:                                              ; preds = %231
  br i1 %218, label %233, label %238

233:                                              ; preds = %232
  %234 = load ptr, ptr %4, align 8
  %235 = zext nneg i32 %217 to i64
  %236 = getelementptr i8, ptr %234, i64 %235
  %237 = add nuw nsw i32 %217, 8
  store i32 %237, ptr %1, align 8
  br label %241

238:                                              ; preds = %232
  %239 = load ptr, ptr %3, align 8
  %240 = getelementptr i8, ptr %239, i64 8
  store ptr %240, ptr %3, align 8
  br label %241

241:                                              ; preds = %238, %233
  %242 = phi ptr [ %236, %233 ], [ %239, %238 ]
  %243 = load i64, ptr %242, align 8
  br label %272

244:                                              ; preds = %231
  br i1 %79, label %245, label %259

245:                                              ; preds = %244
  br i1 %218, label %246, label %251

246:                                              ; preds = %245
  %247 = load ptr, ptr %4, align 8
  %248 = zext nneg i32 %217 to i64
  %249 = getelementptr i8, ptr %247, i64 %248
  %250 = add nuw nsw i32 %217, 8
  store i32 %250, ptr %1, align 8
  br label %254

251:                                              ; preds = %245
  %252 = load ptr, ptr %3, align 8
  %253 = getelementptr i8, ptr %252, i64 8
  store ptr %253, ptr %3, align 8
  br label %254

254:                                              ; preds = %251, %246
  %255 = phi ptr [ %249, %246 ], [ %252, %251 ]
  %256 = load i32, ptr %255, align 4
  %257 = and i32 %256, 65535
  %258 = zext nneg i32 %257 to i64
  br label %272

259:                                              ; preds = %244
  br i1 %218, label %260, label %265

260:                                              ; preds = %259
  %261 = load ptr, ptr %4, align 8
  %262 = zext nneg i32 %217 to i64
  %263 = getelementptr i8, ptr %261, i64 %262
  %264 = add nuw nsw i32 %217, 8
  store i32 %264, ptr %1, align 8
  br label %268

265:                                              ; preds = %259
  %266 = load ptr, ptr %3, align 8
  %267 = getelementptr i8, ptr %266, i64 8
  store ptr %267, ptr %3, align 8
  br label %268

268:                                              ; preds = %265, %260
  %269 = phi ptr [ %263, %260 ], [ %266, %265 ]
  %270 = load i32, ptr %269, align 4
  %271 = zext i32 %270 to i64
  br label %272

272:                                              ; preds = %241, %268, %254, %228
  %273 = phi i64 [ %230, %228 ], [ %243, %241 ], [ %258, %254 ], [ %271, %268 ]
  %274 = sext i32 %36 to i64
  %275 = sext i32 %60 to i64
  %276 = load i8, ptr %76, align 1, !tbaa !5
  %277 = icmp eq i8 %276, 88
  %278 = zext i1 %277 to i32
  tail call fastcc void @kprint(i8 noundef signext %18, i64 noundef %274, i64 noundef %275, i32 noundef 0, i64 noundef %273, i32 noundef 16, i32 noundef %278)
  br label %372

279:                                              ; preds = %74, %74
  %280 = load i32, ptr %1, align 8
  %281 = icmp ult i32 %280, 41
  br i1 %77, label %282, label %294

282:                                              ; preds = %279
  br i1 %281, label %283, label %288

283:                                              ; preds = %282
  %284 = load ptr, ptr %4, align 8
  %285 = zext nneg i32 %280 to i64
  %286 = getelementptr i8, ptr %284, i64 %285
  %287 = add nuw nsw i32 %280, 8
  store i32 %287, ptr %1, align 8
  br label %291

288:                                              ; preds = %282
  %289 = load ptr, ptr %3, align 8
  %290 = getelementptr i8, ptr %289, i64 8
  store ptr %290, ptr %3, align 8
  br label %291

291:                                              ; preds = %288, %283
  %292 = phi ptr [ %286, %283 ], [ %289, %288 ]
  %293 = load i64, ptr %292, align 8
  br label %336

294:                                              ; preds = %279
  br i1 %78, label %295, label %307

295:                                              ; preds = %294
  br i1 %281, label %296, label %301

296:                                              ; preds = %295
  %297 = load ptr, ptr %4, align 8
  %298 = zext nneg i32 %280 to i64
  %299 = getelementptr i8, ptr %297, i64 %298
  %300 = add nuw nsw i32 %280, 8
  store i32 %300, ptr %1, align 8
  br label %304

301:                                              ; preds = %295
  %302 = load ptr, ptr %3, align 8
  %303 = getelementptr i8, ptr %302, i64 8
  store ptr %303, ptr %3, align 8
  br label %304

304:                                              ; preds = %301, %296
  %305 = phi ptr [ %299, %296 ], [ %302, %301 ]
  %306 = load i64, ptr %305, align 8
  br label %336

307:                                              ; preds = %294
  br i1 %79, label %308, label %323

308:                                              ; preds = %307
  br i1 %281, label %309, label %314

309:                                              ; preds = %308
  %310 = load ptr, ptr %4, align 8
  %311 = zext nneg i32 %280 to i64
  %312 = getelementptr i8, ptr %310, i64 %311
  %313 = add nuw nsw i32 %280, 8
  store i32 %313, ptr %1, align 8
  br label %317

314:                                              ; preds = %308
  %315 = load ptr, ptr %3, align 8
  %316 = getelementptr i8, ptr %315, i64 8
  store ptr %316, ptr %3, align 8
  br label %317

317:                                              ; preds = %314, %309
  %318 = phi ptr [ %312, %309 ], [ %315, %314 ]
  %319 = load i32, ptr %318, align 4
  %320 = zext i32 %319 to i64
  %321 = shl i64 %320, 48
  %322 = ashr exact i64 %321, 48
  br label %336

323:                                              ; preds = %307
  br i1 %281, label %324, label %329

324:                                              ; preds = %323
  %325 = load ptr, ptr %4, align 8
  %326 = zext nneg i32 %280 to i64
  %327 = getelementptr i8, ptr %325, i64 %326
  %328 = add nuw nsw i32 %280, 8
  store i32 %328, ptr %1, align 8
  br label %332

329:                                              ; preds = %323
  %330 = load ptr, ptr %3, align 8
  %331 = getelementptr i8, ptr %330, i64 8
  store ptr %331, ptr %3, align 8
  br label %332

332:                                              ; preds = %329, %324
  %333 = phi ptr [ %327, %324 ], [ %330, %329 ]
  %334 = load i32, ptr %333, align 4
  %335 = sext i32 %334 to i64
  br label %336

336:                                              ; preds = %304, %332, %317, %291
  %337 = phi i64 [ %293, %291 ], [ %306, %304 ], [ %322, %317 ], [ %335, %332 ]
  %338 = sext i32 %36 to i64
  %339 = sext i32 %60 to i64
  tail call fastcc void @kprint(i8 noundef signext %18, i64 noundef %338, i64 noundef %339, i32 noundef 1, i64 noundef %337, i32 noundef 10, i32 noundef 0)
  br label %372

340:                                              ; preds = %74
  %341 = load i32, ptr %1, align 8
  %342 = icmp ult i32 %341, 41
  br i1 %342, label %343, label %348

343:                                              ; preds = %340
  %344 = load ptr, ptr %4, align 8
  %345 = zext nneg i32 %341 to i64
  %346 = getelementptr i8, ptr %344, i64 %345
  %347 = add nuw nsw i32 %341, 8
  store i32 %347, ptr %1, align 8
  br label %351

348:                                              ; preds = %340
  %349 = load ptr, ptr %3, align 8
  %350 = getelementptr i8, ptr %349, i64 8
  store ptr %350, ptr %3, align 8
  br label %351

351:                                              ; preds = %348, %343
  %352 = phi ptr [ %346, %343 ], [ %349, %348 ]
  %353 = load ptr, ptr %352, align 8
  %354 = sext i32 %36 to i64
  %355 = ptrtoint ptr %353 to i64
  tail call fastcc void @kprint(i8 noundef signext 48, i64 noundef %354, i64 noundef 16, i32 noundef 0, i64 noundef %355, i32 noundef 16, i32 noundef 0)
  br label %372

356:                                              ; preds = %74
  %357 = load i32, ptr %1, align 8
  %358 = icmp ult i32 %357, 41
  br i1 %358, label %359, label %364

359:                                              ; preds = %356
  %360 = load ptr, ptr %4, align 8
  %361 = zext nneg i32 %357 to i64
  %362 = getelementptr i8, ptr %360, i64 %361
  %363 = add nuw nsw i32 %357, 8
  store i32 %363, ptr %1, align 8
  br label %367

364:                                              ; preds = %356
  %365 = load ptr, ptr %3, align 8
  %366 = getelementptr i8, ptr %365, i64 8
  store ptr %366, ptr %3, align 8
  br label %367

367:                                              ; preds = %364, %359
  %368 = phi ptr [ %362, %359 ], [ %365, %364 ]
  %369 = load ptr, ptr %368, align 8
  tail call fastcc void @kprints(i8 noundef signext %18, i32 noundef %36, ptr noundef %369)
  br label %372

370:                                              ; preds = %74
  tail call void @kputchar(ptr noundef nonnull @write, ptr noundef null, i8 noundef signext 37)
  %371 = load i8, ptr %76, align 1, !tbaa !5
  tail call void @kputchar(ptr noundef nonnull @write, ptr noundef null, i8 noundef signext %371)
  br label %372

372:                                              ; preds = %80, %92, %152, %212, %272, %336, %351, %367, %370, %8
  %373 = phi ptr [ %6, %8 ], [ %76, %370 ], [ %76, %367 ], [ %76, %351 ], [ %76, %336 ], [ %76, %272 ], [ %76, %212 ], [ %76, %152 ], [ %76, %92 ], [ %76, %80 ]
  %374 = getelementptr inbounds i8, ptr %373, i64 1
  br label %5, !llvm.loop !11

375:                                              ; preds = %5
  ret void
}

; Function Attrs: nofree noinline nounwind uwtable
define internal void @write(ptr nocapture readnone %0, i8 noundef signext %1) #3 {
  %3 = sext i8 %1 to i32
  %4 = tail call i32 @putchar(i32 noundef %3)
  ret void
}

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn
declare void @llvm.va_end(ptr) #2

; Function Attrs: mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) #1

; Function Attrs: noinline nounwind uwtable
define dso_local noundef i32 @main(i32 noundef %0, ptr nocapture noundef readnone %1) local_unnamed_addr #0 {
  tail call void (ptr, ...) @kprintf(ptr noundef nonnull @.str, ptr noundef nonnull @.str.1, i32 noundef 1, i32 noundef 2, i32 noundef 3, i32 noundef 4, i32 noundef 5, i32 noundef 6, i32 noundef 7, i32 noundef 8, i32 noundef 9, i32 noundef 10)
  ret i32 0
}

; Function Attrs: noinline nounwind uwtable
define internal fastcc void @kprint(i8 noundef signext %0, i64 noundef %1, i64 noundef %2, i32 noundef %3, i64 noundef %4, i32 noundef %5, i32 noundef %6) unnamed_addr #0 {
  %8 = alloca [65 x i8], align 16
  call void @llvm.lifetime.start.p0(i64 65, ptr nonnull %8) #8
  %9 = icmp eq i32 %3, 0
  br i1 %9, label %20, label %10

10:                                               ; preds = %7
  %11 = icmp slt i64 %4, 0
  br i1 %11, label %12, label %15

12:                                               ; preds = %10
  %13 = sub nsw i64 0, %4
  %14 = tail call i64 @llvm.usub.sat.i64(i64 %1, i64 1)
  br label %26

15:                                               ; preds = %10
  switch i8 %0, label %20 [
    i8 43, label %16
    i8 32, label %18
  ]

16:                                               ; preds = %15
  %17 = tail call i64 @llvm.usub.sat.i64(i64 %1, i64 1)
  br label %20

18:                                               ; preds = %15
  %19 = tail call i64 @llvm.usub.sat.i64(i64 %1, i64 1)
  br label %20

20:                                               ; preds = %18, %16, %7, %15
  %21 = phi i64 [ %17, %16 ], [ %19, %18 ], [ %1, %15 ], [ %1, %7 ]
  %22 = phi i1 [ false, %16 ], [ false, %18 ], [ true, %15 ], [ true, %7 ]
  %23 = phi i8 [ 43, %16 ], [ 32, %18 ], [ 0, %15 ], [ 0, %7 ]
  %24 = icmp eq i64 %4, 0
  br i1 %24, label %25, label %26

25:                                               ; preds = %20
  store i16 48, ptr %8, align 16
  br label %32

26:                                               ; preds = %12, %20
  %27 = phi i8 [ 45, %12 ], [ %23, %20 ]
  %28 = phi i1 [ false, %12 ], [ %22, %20 ]
  %29 = phi i64 [ %14, %12 ], [ %21, %20 ]
  %30 = phi i64 [ %13, %12 ], [ %4, %20 ]
  %31 = call fastcc ptr @do_print(ptr noundef nonnull %8, i64 noundef %30, i32 noundef %5, i32 noundef %6)
  br label %32

32:                                               ; preds = %26, %25
  %33 = phi i8 [ %27, %26 ], [ %23, %25 ]
  %34 = phi i1 [ %28, %26 ], [ %22, %25 ]
  %35 = phi i64 [ %29, %26 ], [ %21, %25 ]
  %36 = call i64 @strlen(ptr noundef nonnull dereferenceable(1) %8) #9
  %37 = call i64 @llvm.umax.i64(i64 %36, i64 %2)
  %38 = call i64 @llvm.umax.i64(i64 %35, i64 %37)
  switch i8 %0, label %48 [
    i8 45, label %57
    i8 48, label %39
  ]

39:                                               ; preds = %32
  %40 = sub i64 %38, %37
  %41 = icmp ult i64 %37, %35
  br i1 %41, label %42, label %46

42:                                               ; preds = %39, %42
  %43 = phi i64 [ %44, %42 ], [ 0, %39 ]
  call void @kputchar(ptr noundef nonnull @write, ptr noundef null, i8 noundef signext 48)
  %44 = add nuw i64 %43, 1
  %45 = icmp eq i64 %44, %40
  br i1 %45, label %46, label %42, !llvm.loop !12

46:                                               ; preds = %42, %39
  br i1 %34, label %57, label %47

47:                                               ; preds = %46
  call void @kputchar(ptr noundef nonnull @write, ptr noundef null, i8 noundef signext %33)
  br label %57

48:                                               ; preds = %32
  br i1 %34, label %50, label %49

49:                                               ; preds = %48
  call void @kputchar(ptr noundef nonnull @write, ptr noundef null, i8 noundef signext %33)
  br label %50

50:                                               ; preds = %49, %48
  %51 = sub i64 %38, %37
  %52 = icmp ult i64 %37, %35
  br i1 %52, label %53, label %57

53:                                               ; preds = %50, %53
  %54 = phi i64 [ %55, %53 ], [ 0, %50 ]
  call void @kputchar(ptr noundef nonnull @write, ptr noundef null, i8 noundef signext 32)
  %55 = add nuw i64 %54, 1
  %56 = icmp eq i64 %55, %51
  br i1 %56, label %57, label %53, !llvm.loop !13

57:                                               ; preds = %53, %50, %32, %47, %46
  %58 = call i64 @strlen(ptr noundef nonnull dereferenceable(1) %8) #9
  %59 = icmp eq i64 %37, %58
  br i1 %59, label %63, label %60

60:                                               ; preds = %57
  %61 = icmp eq i8 %0, 48
  %62 = select i1 %61, i8 48, i8 32
  br label %66

63:                                               ; preds = %66, %57
  %64 = load i8, ptr %8, align 16
  %65 = icmp eq i8 %64, 0
  br i1 %65, label %79, label %72

66:                                               ; preds = %60, %66
  %67 = phi i64 [ 0, %60 ], [ %68, %66 ]
  call void @kputchar(ptr noundef nonnull @write, ptr noundef null, i8 noundef signext %62)
  %68 = add nuw i64 %67, 1
  %69 = call i64 @strlen(ptr noundef nonnull dereferenceable(1) %8) #9
  %70 = sub i64 %37, %69
  %71 = icmp ult i64 %68, %70
  br i1 %71, label %66, label %63, !llvm.loop !14

72:                                               ; preds = %63, %72
  %73 = phi i64 [ %76, %72 ], [ 0, %63 ]
  %74 = getelementptr inbounds [65 x i8], ptr %8, i64 0, i64 %73
  %75 = load i8, ptr %74, align 1, !tbaa !5
  call void @kputchar(ptr noundef nonnull @write, ptr noundef null, i8 noundef signext %75)
  %76 = add nuw i64 %73, 1
  %77 = call i64 @strlen(ptr noundef nonnull dereferenceable(1) %8) #9
  %78 = icmp ult i64 %76, %77
  br i1 %78, label %72, label %79, !llvm.loop !15

79:                                               ; preds = %72, %63
  %80 = icmp eq i8 %0, 45
  br i1 %80, label %81, label %90

81:                                               ; preds = %79
  %82 = call i64 @strlen(ptr noundef nonnull dereferenceable(1) %8) #9
  %83 = icmp eq i64 %38, %82
  br i1 %83, label %90, label %84

84:                                               ; preds = %81, %84
  %85 = phi i64 [ %86, %84 ], [ 0, %81 ]
  call void @kputchar(ptr noundef nonnull @write, ptr noundef null, i8 noundef signext 32)
  %86 = add nuw i64 %85, 1
  %87 = call i64 @strlen(ptr noundef nonnull dereferenceable(1) %8) #9
  %88 = sub i64 %38, %87
  %89 = icmp ult i64 %86, %88
  br i1 %89, label %84, label %90, !llvm.loop !16

90:                                               ; preds = %84, %81, %79
  call void @llvm.lifetime.end.p0(i64 65, ptr nonnull %8) #8
  ret void
}

; Function Attrs: noinline nounwind uwtable
define internal fastcc void @kprints(i8 noundef signext %0, i32 noundef %1, ptr nocapture noundef readonly %2) unnamed_addr #0 {
  %4 = tail call i64 @strlen(ptr noundef nonnull dereferenceable(1) %2) #9
  %5 = trunc i64 %4 to i32
  %6 = sub i32 %1, %5
  switch i8 %0, label %13 [
    i8 43, label %7
    i8 0, label %7
  ]

7:                                                ; preds = %3, %3
  %8 = icmp sgt i32 %6, 0
  br i1 %8, label %9, label %13

9:                                                ; preds = %7, %9
  %10 = phi i32 [ %11, %9 ], [ 0, %7 ]
  tail call void @kputchar(ptr noundef nonnull @write, ptr noundef null, i8 noundef signext 32)
  %11 = add nuw nsw i32 %10, 1
  %12 = icmp eq i32 %11, %6
  br i1 %12, label %13, label %9, !llvm.loop !17

13:                                               ; preds = %9, %7, %3
  %14 = load i8, ptr %2, align 1, !tbaa !5
  %15 = icmp eq i8 %14, 0
  br i1 %15, label %22, label %16

16:                                               ; preds = %13, %16
  %17 = phi i8 [ %20, %16 ], [ %14, %13 ]
  %18 = phi ptr [ %19, %16 ], [ %2, %13 ]
  tail call void @kputchar(ptr noundef nonnull @write, ptr noundef null, i8 noundef signext %17)
  %19 = getelementptr inbounds i8, ptr %18, i64 1
  %20 = load i8, ptr %19, align 1, !tbaa !5
  %21 = icmp eq i8 %20, 0
  br i1 %21, label %22, label %16, !llvm.loop !18

22:                                               ; preds = %16, %13
  %23 = icmp eq i8 %0, 45
  %24 = icmp sgt i32 %6, 0
  %25 = select i1 %23, i1 %24, i1 false
  br i1 %25, label %26, label %30

26:                                               ; preds = %22, %26
  %27 = phi i32 [ %28, %26 ], [ 0, %22 ]
  tail call void @kputchar(ptr noundef nonnull @write, ptr noundef null, i8 noundef signext 32)
  %28 = add nuw nsw i32 %27, 1
  %29 = icmp eq i32 %28, %6
  br i1 %29, label %30, label %26, !llvm.loop !19

30:                                               ; preds = %26, %22
  ret void
}

; Function Attrs: nofree noinline nosync nounwind memory(write, inaccessiblemem: none) uwtable
define internal fastcc noundef ptr @do_print(ptr noundef %0, i64 noundef %1, i32 noundef %2, i32 noundef %3) unnamed_addr #4 {
  %5 = icmp eq i64 %1, 0
  br i1 %5, label %16, label %6

6:                                                ; preds = %4
  %7 = zext nneg i32 %2 to i64
  %8 = udiv i64 %1, %7
  %9 = tail call fastcc ptr @do_print(ptr noundef %0, i64 noundef %8, i32 noundef %2, i32 noundef %3)
  %10 = icmp eq i32 %3, 0
  %11 = urem i64 %1, %7
  %12 = getelementptr inbounds i8, ptr %9, i64 1
  %13 = select i1 %10, ptr @do_print.DIGIT, ptr @do_print.DIGIT_UPPER
  %14 = getelementptr inbounds [17 x i8], ptr %13, i64 0, i64 %11
  %15 = load i8, ptr %14, align 1, !tbaa !5
  store i8 %15, ptr %9, align 1, !tbaa !5
  br label %16

16:                                               ; preds = %6, %4
  %17 = phi ptr [ %0, %4 ], [ %12, %6 ]
  store i8 0, ptr %17, align 1, !tbaa !5
  ret ptr %17
}

; Function Attrs: mustprogress nofree nounwind willreturn memory(argmem: read)
declare i64 @strlen(ptr nocapture noundef) local_unnamed_addr #5

; Function Attrs: nofree nounwind
declare noundef i32 @putchar(i32 noundef) local_unnamed_addr #6

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.usub.sat.i64(i64, i64) #7

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.umax.i64(i64, i64) #7

attributes #0 = { noinline nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { mustprogress nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { mustprogress nocallback nofree nosync nounwind willreturn }
attributes #3 = { nofree noinline nounwind uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #4 = { nofree noinline nosync nounwind memory(write, inaccessiblemem: none) uwtable "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #5 = { mustprogress nofree nounwind willreturn memory(argmem: read) "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #6 = { nofree nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #7 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #8 = { nounwind }
attributes #9 = { nounwind willreturn memory(read) }

!llvm.module.flags = !{!0, !1, !2, !3}
!llvm.ident = !{!4}

!0 = !{i32 1, !"wchar_size", i32 4}
!1 = !{i32 8, !"PIC Level", i32 2}
!2 = !{i32 7, !"PIE Level", i32 2}
!3 = !{i32 7, !"uwtable", i32 2}
!4 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!5 = !{!6, !6, i64 0}
!6 = !{!"omnipotent char", !7, i64 0}
!7 = !{!"Simple C/C++ TBAA"}
!8 = distinct !{!8, !9}
!9 = !{!"llvm.loop.mustprogress"}
!10 = distinct !{!10, !9}
!11 = distinct !{!11, !9}
!12 = distinct !{!12, !9}
!13 = distinct !{!13, !9}
!14 = distinct !{!14, !9}
!15 = distinct !{!15, !9}
!16 = distinct !{!16, !9}
!17 = distinct !{!17, !9}
!18 = distinct !{!18, !9}
!19 = distinct !{!19, !9}
